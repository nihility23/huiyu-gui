use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::font::Font;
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
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::rect::Rect;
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
    pub font_family: String,
    pub font_weight: String,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub is_readonly: bool,
    pub is_multiline: bool,
    pub is_clearable: bool,
    pub is_dragging: bool,
    pub drag_start_cursor: usize,
    pub background_color: Option<Color>,
    pub foreground_color: Color,
    pub cursor_color: Color,
    pub selection_color: Color,
    pub placeholder: String,
    pub placeholder_color: Color,
    pub placeholder_font_size: f32,
    pub placeholder_font_family: String,
    pub placeholder_font_weight: String,
    pub prefix_icon: Option<String>,
    pub prefix_icon_width: f32,
    pub prefix_icon_height: f32,
    pub suffix_icon: Option<String>,
    pub suffix_icon_width: f32,
    pub suffix_icon_height: f32,
    cursor_visible: Cell<bool>,
    pub scroll_offset: f32,
    pub ime_preedit: Option<String>,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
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
            font_family: "sans-serif".to_string(),
            font_weight: "normal".to_string(),
            is_focused: false,
            is_hovered: false,
            is_pressed: false,
            is_readonly: false,
            is_multiline: false,
            is_clearable: false,
            is_dragging: false,
            drag_start_cursor: 0,
            background_color: Some(Color::rgb(50, 50, 55)),
            foreground_color: Color::rgb(220, 220, 220),
            cursor_color: Color::rgb(100, 150, 250),
            selection_color: Color::rgba(100, 150, 250, 128),
            placeholder: "Enter text...".to_string(),
            placeholder_color: Color::rgb(120, 120, 120),
            placeholder_font_size: 14.0,
            placeholder_font_family: "sans-serif".to_string(),
            placeholder_font_weight: "normal".to_string(),
            prefix_icon: None,
            prefix_icon_width: 16.0,
            prefix_icon_height: 16.0,
            suffix_icon: None,
            suffix_icon_width: 16.0,
            suffix_icon_height: 16.0,
            cursor_visible: Cell::new(true),
            scroll_offset: 0.0,
            ime_preedit: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
        }
    }
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = text.chars().count();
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
        
        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.insert(byte_idx, c);
        self.cursor += 1;
    }

    pub fn backspace(&mut self) {
        if self.is_readonly || self.cursor == 0 {
            return;
        }
        
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
            return;
        }
        
        let byte_idx = self.char_index_to_byte(self.cursor - 1);
        self.text.remove(byte_idx);
        self.cursor -= 1;
    }

    pub fn delete(&mut self) {
        if self.is_readonly {
            return;
        }
        
        let char_count = self.text.chars().count();
        if self.cursor >= char_count {
            return;
        }
        
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
            return;
        }
        
        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.remove(byte_idx);
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        let char_count = self.text.chars().count();
        if self.cursor < char_count {
            self.cursor += 1;
        }
    }

    pub fn move_cursor_home(&mut self) {
        self.cursor = 0;
    }

    pub fn move_cursor_end(&mut self) {
        self.cursor = self.text.chars().count();
    }

    fn char_index_to_byte(&self, char_idx: usize) -> usize {
        self.text.char_indices()
            .nth(char_idx)
            .map(|(idx, _)| idx)
            .unwrap_or(self.text.len())
    }

    fn byte_to_char_index(&self, byte_idx: usize) -> usize {
        self.text.char_indices()
            .position(|(idx, _)| idx >= byte_idx)
            .unwrap_or(self.text.chars().count())
    }

    fn delete_selection(&mut self) {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end {
                (start, end)
            } else {
                (end, start)
            };
            let start_byte = self.char_index_to_byte(min);
            let end_byte = self.char_index_to_byte(max);
            self.text.drain(start_byte..end_byte);
            self.cursor = min;
        }
        self.selection_start = None;
        self.selection_end = None;
    }

    pub fn update_scroll_offset(&mut self, render: &dyn huiyu_gui_graphics::render::Render) {
        let border_width = 1.5f32;
        let visible_width = self.width - self.padding_left - self.padding_right - 2.0 * border_width;
        
        if visible_width <= 0.0 {
            return;
        }
        
        let mut text_width = render.get_text_width(&self.text, self.font_size);
        if let Some(ref preedit) = self.ime_preedit {
            text_width += render.get_text_width(preedit, self.font_size);
        }
        
        if text_width <= visible_width {
            self.scroll_offset = 0.0;
            return;
        }
        
        let mut cursor_x = if self.cursor == 0 {
            0.0
        } else {
            let text_before_cursor: String = self.text.chars().take(self.cursor).collect();
            render.get_text_width(&text_before_cursor, self.font_size)
        };
        
        if let Some(ref preedit) = self.ime_preedit {
            cursor_x += render.get_text_width(preedit, self.font_size);
        }
        
        let cursor_visible_x = cursor_x - self.scroll_offset;
        
        if cursor_visible_x > visible_width - 5.0 {
            self.scroll_offset = cursor_x - visible_width + 5.0;
        } else if cursor_visible_x < 5.0 {
            self.scroll_offset = (cursor_x - 5.0).max(0.0);
        }
        
        let max_scroll = text_width - visible_width;
        if self.scroll_offset > max_scroll {
            self.scroll_offset = max_scroll;
        }
        if self.scroll_offset < 0.0 {
            self.scroll_offset = 0.0;
        }
    }

    pub fn set_ime_preedit(&mut self, preedit: Option<String>) {
        self.ime_preedit = preedit;
    }

    pub fn commit_ime_text(&mut self, text: &str) {
        for c in text.chars() {
            self.insert_char(c);
        }
        self.ime_preedit = None;
    }

    pub fn set_cursor_from_click(&mut self, click_x: f32, render: &dyn huiyu_gui_graphics::render::Render) {
        let border_width = 1.5f32;
        let text_start_x = self.x + self.padding_left + border_width;
        let relative_x = click_x - text_start_x + self.scroll_offset;
        
        tracing::debug!("set_cursor_from_click: click_x={}, text_start_x={}, scroll_offset={}, relative_x={}", 
                       click_x, text_start_x, self.scroll_offset, relative_x);
        
        if relative_x <= 0.0 {
            self.cursor = 0;
            tracing::debug!("set_cursor_from_click: cursor set to 0");
            return;
        }
        
        let chars: Vec<char> = self.text.chars().collect();
        let mut best_pos = 0;
        let mut best_diff = relative_x;
        
        for i in 0..=chars.len() {
            let text_before: String = chars.iter().take(i).collect();
            let width = render.get_text_width(&text_before, self.font_size);
            let diff = (relative_x - width).abs();
            
            tracing::debug!("position {}: text_before='{}', width={}, diff={}", i, text_before, width, diff);
            
            if diff < best_diff {
                best_diff = diff;
                best_pos = i;
            }
        }
        
        self.cursor = best_pos;
        tracing::debug!("set_cursor_from_click: cursor set to {} (char position)", best_pos);
    }
    
    pub fn start_drag_selection(&mut self, render: &dyn huiyu_gui_graphics::render::Render) {
        self.is_dragging = true;
        self.drag_start_cursor = self.cursor;
        self.selection_start = Some(self.cursor);
        self.selection_end = Some(self.cursor);
        tracing::debug!("start_drag_selection: start_cursor={}", self.cursor);
    }
    
    pub fn update_drag_selection(&mut self, click_x: f32, render: &dyn huiyu_gui_graphics::render::Render) -> bool {
        if !self.is_dragging {
            return false;
        }
        
        let old_selection_end = self.selection_end;
        self.set_cursor_from_click(click_x, render);
        
        let new_selection_end = Some(self.cursor);
        if old_selection_end != new_selection_end {
            self.selection_start = Some(self.drag_start_cursor);
            self.selection_end = new_selection_end;
            tracing::debug!("update_drag_selection: start={}, end={}", self.drag_start_cursor, self.cursor);
            return true;
        }
        false
    }
    
    pub fn end_drag_selection(&mut self) -> Option<String> {
        if !self.is_dragging {
            return None;
        }
        
        self.is_dragging = false;
        let selected = self.get_selected_text();
        
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            if start == end {
                self.selection_start = None;
                self.selection_end = None;
                tracing::debug!("end_drag_selection: no selection (start == end)");
                return None;
            }
        }
        
        tracing::debug!("end_drag_selection: selected text='{}'", selected.as_ref().unwrap_or(&String::new()));
        selected
    }
    
    pub fn get_selected_text(&self) -> Option<String> {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            if start == end {
                return None;
            }
            let (min, max) = if start < end { (start, end) } else { (end, start) };
            let selected: String = self.text.chars().skip(min).take(max - min).collect();
            if selected.is_empty() {
                None
            } else {
                Some(selected)
            }
        } else {
            None
        }
    }
    
    pub fn clear_selection(&mut self) {
        self.selection_start = None;
        self.selection_end = None;
    }
}

impl Input {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        
        if !self.visible {
            return;
        }

        let actual_border_width = self.border_width.unwrap_or(1.5);
        let bg_color = if let Some(color) = self.background_color {
            Color::rgba(color.red, color.green, color.blue, self.opacity)
        } else {
            Color::rgba(50, 50, 55, self.opacity)
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let bg_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let bg_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(bg_rect, bg_draw_attr)));

            if actual_border_width > 0.0 {
                let border_color = if let Some(ref color) = self.border_color {
                    Self::parse_border_color(color)
                } else if self.is_focused {
                    Color::rgb(100, 150, 250)
                } else if self.is_hovered {
                    Color::rgb(100, 100, 110)
                } else {
                    Color::rgb(80, 80, 90)
                };
                let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                let border_draw_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(border_rect, border_draw_attr)));
            }
        } else {
            let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let bg_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(bg_rect, bg_draw_attr)));

            if actual_border_width > 0.0 {
                let border_color = if let Some(ref color) = self.border_color {
                    Self::parse_border_color(color)
                } else if self.is_focused {
                    Color::rgb(100, 150, 250)
                } else if self.is_hovered {
                    Color::rgb(100, 100, 110)
                } else {
                    Color::rgb(80, 80, 90)
                };
                let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

                let top_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(top_rect, border_draw_attr.clone())));

                let bottom_rect = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(bottom_rect, border_draw_attr.clone())));

                let left_rect = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(left_rect, border_draw_attr.clone())));

                let right_rect = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(right_rect, border_draw_attr)));
            }
        }

        let text_x = self.x + self.padding_left + actual_border_width - self.scroll_offset;
        let text_y = self.y + (self.height - self.font_size * 0.3) / 2.0 + self.font_size * 0.8;

        let clip_rect = Rect::new(
            self.x + actual_border_width,
            self.y + actual_border_width,
            self.width - 2.0 * actual_border_width,
            self.height - 2.0 * actual_border_width
        );

        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end { (start, end) } else { (end, start) };
            let before_selection: String = self.text.chars().take(min).collect();
            let selection_text: String = self.text.chars().skip(min).take(max - min).collect();
            
            let before_width = render.get_text_width(&before_selection, self.font_size);
            let selection_width = render.get_text_width(&selection_text, self.font_size);
            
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
                clip_mask: Some(clip_rect.clone()),
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(sel_rect, sel_draw_attr)));
        }

        if self.text.is_empty() && self.ime_preedit.is_none() {
            let font = Font::new(self.placeholder_font_family.clone(), self.placeholder_font_size);
            let mut text = Text::new(text_x as i32, text_y as i32, self.placeholder.clone());
            text.font = font;
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.placeholder_color)))
                .clip_mask(clip_rect.clone());
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        } else {
            let font = Font::new(self.font_family.clone(), self.font_size);
            let mut text = Text::new(text_x as i32, text_y as i32, self.text.clone());
            text.font = font.clone();
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.foreground_color)))
                .clip_mask(clip_rect.clone());
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            
            if let Some(ref preedit) = self.ime_preedit {
                let text_before_cursor: String = self.text.chars().take(self.cursor).collect();
                let cursor_text_x = text_x + render.get_text_width(&text_before_cursor, self.font_size);
                let mut preedit_text = Text::new(cursor_text_x as i32, text_y as i32, preedit.clone());
                preedit_text.font = font;
                let preedit_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))))
                    .clip_mask(clip_rect);
                render.draw_shape(Shape::Text(ShapeAttr(preedit_text, preedit_draw_attr)));
            }
        }

        self.render_cursor(render);
        self.render_clear_button(render);
    }
    
    fn render_clear_button(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        if !self.is_clearable || !self.is_hovered || self.text.is_empty() {
            return;
        }
        
        let clear_btn_size = 16.0f32;
        let clear_btn_x = self.x + self.width - clear_btn_size - 8.0;
        let clear_btn_y = self.y + (self.height - clear_btn_size) / 2.0;
        
        let clear_bg_color = Color::rgba(100, 100, 110, 200);
        let bg_rect = Rectangle {
            x: clear_btn_x as i32,
            y: clear_btn_y as i32,
            width: clear_btn_size as i32,
            height: clear_btn_size as i32,
            radius: None,
        };
        let bg_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(clear_bg_color),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(bg_rect, bg_draw_attr)));
        
        let x_color = Color::rgb(200, 200, 200);
        let x_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(x_color),
            }),
            clip_mask: None,
            transform: None,
        };
        
        let padding = 4.0f32;
        let line_width = 2.0f32;
        
        let line1 = Rectangle {
            x: (clear_btn_x + padding) as i32,
            y: (clear_btn_y + padding) as i32,
            width: line_width as i32,
            height: (clear_btn_size - 2.0 * padding) as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(line1, x_draw_attr.clone())));
        
        let line2 = Rectangle {
            x: (clear_btn_x + clear_btn_size - padding - line_width) as i32,
            y: (clear_btn_y + padding) as i32,
            width: line_width as i32,
            height: (clear_btn_size - 2.0 * padding) as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(line2, x_draw_attr)));
    }
    
    pub fn is_clear_button_clicked(&self, click_x: f32, click_y: f32) -> bool {
        if !self.is_clearable || self.text.is_empty() {
            return false;
        }
        
        let clear_btn_size = 16.0f32;
        let clear_btn_x = self.x + self.width - clear_btn_size - 8.0;
        let clear_btn_y = self.y + (self.height - clear_btn_size) / 2.0;
        
        click_x >= clear_btn_x && click_x <= clear_btn_x + clear_btn_size &&
        click_y >= clear_btn_y && click_y <= clear_btn_y + clear_btn_size
    }
    
    pub fn clear_text(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.scroll_offset = 0.0;
        self.selection_start = None;
        self.selection_end = None;
    }
    
    pub fn render_cursor(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        if !self.is_focused {
            return;
        }
        
        let border_width = 1.5f32;
        let text_x = self.x + self.padding_left + border_width - self.scroll_offset;
        
        let mut cursor_x = if self.text.is_empty() {
            text_x
        } else {
            let text_before_cursor: String = self.text.chars().take(self.cursor).collect();
            text_x + render.get_text_width(&text_before_cursor, self.font_size)
        };
        
        if let Some(ref preedit) = self.ime_preedit {
            cursor_x += render.get_text_width(preedit, self.font_size);
        }
        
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
        
        let clip_rect = Rect::new(
            self.x + border_width,
            self.y + border_width,
            self.width - 2.0 * border_width,
            self.height - 2.0 * border_width
        );
        
        let cursor_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(color),
            }),
            clip_mask: Some(clip_rect),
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

    fn parse_border_color(color: &str) -> Color {
        let color = color.trim();
        if color.starts_with('#') {
            let hex = color.trim_start_matches('#');
            match hex.len() {
                6 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
                    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
                    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
                    Color::rgb(r, g, b)
                }
                8 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
                    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
                    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
                    let _a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
                    Color::rgb(r, g, b)
                }
                _ => Color::rgb(80, 80, 90),
            }
        } else {
            match color.to_lowercase().as_str() {
                "red" => Color::rgb(255, 0, 0),
                "green" => Color::rgb(0, 255, 0),
                "blue" => Color::rgb(0, 0, 255),
                "white" => Color::rgb(255, 255, 255),
                "black" => Color::rgb(0, 0, 0),
                "gray" => Color::rgb(128, 128, 128),
                _ => Color::rgb(80, 80, 90),
            }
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
