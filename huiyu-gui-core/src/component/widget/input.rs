use huiyu_gui_ui::style::color::Color;
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::basic_shape::text::Text;
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
#[cfg(feature = "tiny-skia")]
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::component::widget::widget_trait::Widget;
use std::cell::Cell;

#[derive(Debug)]
pub struct Input {
    pub id: i64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub opacity: u8,
    pub visible: bool,
    pub padding_left: f32,
    pub padding_right: f32,
    pub padding_top: f32,
    pub padding_bottom: f32,
    pub text: String,
    pub cursor: usize,
    pub selection_start: Option<usize>,
    pub selection_end: Option<usize>,
    pub text_align: TextAlign,
    pub font_size: f32,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub is_readonly: bool,
    pub is_multiline: bool,
    pub background_color: Option<Color>,
    pub foreground_color: Color,
    pub cursor_color: Color,
    pub selection_color: Color,
    pub placeholder: String,
    pub placeholder_color: Color,
    cursor_visible: Cell<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

impl Default for Input {
    fn default() -> Self {
        Self {
            id: 0,
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 40.0,
            opacity: 255,
            visible: true,
            padding_left: 8.0,
            padding_right: 8.0,
            padding_top: 8.0,
            padding_bottom: 8.0,
            text: String::new(),
            cursor: 0,
            selection_start: None,
            selection_end: None,
            text_align: TextAlign::Left,
            font_size: 14.0,
            is_focused: false,
            is_hovered: false,
            is_pressed: false,
            is_readonly: false,
            is_multiline: false,
            background_color: Some(Color::rgb(50, 50, 55)),
            foreground_color: Color::rgb(220, 220, 220),
            cursor_color: Color::rgb(100, 150, 250),
            selection_color: Color::rgba(100, 150, 250, 128),
            placeholder: "Enter text...".to_string(),
            placeholder_color: Color::rgb(120, 120, 120),
            cursor_visible: Cell::new(true),
        }
    }
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = self.text.len();
        self.selection_start = None;
        self.selection_end = None;
    }

    pub fn insert_char(&mut self, c: char) {
        if self.is_readonly {
            return;
        }
        
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
        }
        
        self.text.insert(self.cursor, c);
        self.cursor += c.len_utf8();
    }

    pub fn backspace(&mut self) {
        if self.is_readonly || self.cursor == 0 {
            return;
        }
        
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
            return;
        }
        
        let mut char_indices = self.text.char_indices().rev();
        if let Some((idx, _)) = char_indices.find(|(idx, _)| *idx < self.cursor) {
            self.text.remove(idx);
            self.cursor = idx;
        }
    }

    pub fn delete(&mut self) {
        if self.is_readonly || self.cursor >= self.text.len() {
            return;
        }
        
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
            return;
        }
        
        let mut char_indices = self.text.char_indices();
        if let Some((idx, _)) = char_indices.find(|(idx, _)| *idx == self.cursor) {
            self.text.remove(idx);
        }
    }

    pub fn move_cursor_left(&mut self) {
        let mut char_indices = self.text.char_indices().rev();
        if let Some((idx, _)) = char_indices.find(|(idx, _)| *idx < self.cursor) {
            self.cursor = idx;
        }
    }

    pub fn move_cursor_right(&mut self) {
        let mut char_indices = self.text.char_indices();
        if let Some((idx, _)) = char_indices.find(|(idx, _)| *idx > self.cursor) {
            self.cursor = idx;
        } else {
            self.cursor = self.text.len();
        }
    }

    pub fn move_cursor_home(&mut self) {
        self.cursor = 0;
    }

    pub fn move_cursor_end(&mut self) {
        self.cursor = self.text.len();
    }

    fn delete_selection(&mut self) {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end {
                (start, end)
            } else {
                (end, start)
            };
            self.text.drain(min..max);
            self.cursor = min;
        }
        self.selection_start = None;
        self.selection_end = None;
    }
}

impl Input {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        if !self.visible {
            return;
        }

        let border_width = 1.5f32;
        let bg_color = if let Some(color) = self.background_color {
            Color::rgba(color.red, color.green, color.blue, self.opacity)
        } else {
            Color::rgba(50, 50, 55, self.opacity)
        };

        let bg_rect = Rectangle {
            x: self.x as i32,
            y: self.y as i32,
            width: self.width as i32,
            height: self.height as i32,
            radius: None,
        };
        let bg_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(bg_color),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(bg_rect, bg_draw_attr)));

        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else if self.is_hovered {
            Color::rgb(100, 100, 110)
        } else {
            Color::rgb(80, 80, 90)
        };

        let border_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(border_color),
            }),
            clip_mask: None,
            transform: None,
        };

        let top_rect = Rectangle {
            x: self.x as i32,
            y: self.y as i32,
            width: self.width as i32,
            height: border_width as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(top_rect, border_draw_attr.clone())));

        let bottom_rect = Rectangle {
            x: self.x as i32,
            y: (self.y + self.height - border_width) as i32,
            width: self.width as i32,
            height: border_width as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(bottom_rect, border_draw_attr.clone())));

        let left_rect = Rectangle {
            x: self.x as i32,
            y: self.y as i32,
            width: border_width as i32,
            height: self.height as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(left_rect, border_draw_attr.clone())));

        let right_rect = Rectangle {
            x: (self.x + self.width - border_width) as i32,
            y: self.y as i32,
            width: border_width as i32,
            height: self.height as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(right_rect, border_draw_attr)));

        let text_x = self.x + self.padding_left + border_width;
        let text_y = self.y + (self.height + self.font_size) / 2.0 - self.padding_top;

        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end { (start, end) } else { (end, start) };
            let before_selection = &self.text[0..min];
            let selection_text = &self.text[min..max];
            
            let before_width = render.get_text_width(before_selection, self.font_size);
            let selection_width = render.get_text_width(selection_text, self.font_size);
            
            let sel_rect = Rectangle {
                x: (text_x + before_width) as i32,
                y: (self.y + self.padding_top) as i32,
                width: selection_width as i32,
                height: (self.height - self.padding_top - self.padding_bottom) as i32,
                radius: None,
            };
            let sel_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(self.selection_color),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(sel_rect, sel_draw_attr)));
        }

        if self.text.is_empty() {
            let text = Text::new(text_x as i32, text_y as i32, self.placeholder.clone());
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.placeholder_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        } else {
            let text = Text::new(text_x as i32, text_y as i32, self.text.clone());
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.foreground_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }

        self.render_cursor(render);
    }
    
    pub fn render_cursor(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        if !self.is_focused {
            return;
        }
        
        let border_width = 1.5f32;
        let text_x = self.x + self.padding_left + border_width;
        
        let cursor_x = if self.text.is_empty() {
            text_x
        } else {
            text_x + render.get_text_width(&self.text[0..self.cursor], self.font_size)
        };
        let cursor_rect = Rectangle {
            x: cursor_x as i32,
            y: (self.y + self.padding_top) as i32,
            width: 2,
            height: (self.height - self.padding_top - self.padding_bottom) as i32,
            radius: None,
        };
        
        let color = if self.cursor_visible.get() {
            self.cursor_color
        } else {
            self.background_color.unwrap_or(Color::rgb(50, 50, 55))
        };
        
        let cursor_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(color),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(cursor_rect, cursor_draw_attr)));
    }
    
    pub fn toggle_cursor(&self) {
        if self.is_focused {
            self.cursor_visible.set(!self.cursor_visible.get());
        }
    }
    
    pub fn is_cursor_visible(&self) -> bool {
        self.cursor_visible.get()
    }
    
    pub fn set_focused(&mut self, focused: bool) {
        self.is_focused = focused;
        if focused {
            self.cursor_visible.set(true);
        }
    }
}

impl Widget for Input {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        Input::render(self, render);
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
