//! 多行文本输入框控件模块
//! 提供多行文本输入功能，支持光标管理、文本选择、IME输入和滚动

use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::rect::Rect;
use huiyu_gui_graphics::render::Render;
use crate::component::widget::widget_trait::Widget;
use std::cell::Cell;

/// 多行文本输入框结构体
#[derive(Debug)]
pub struct TextArea {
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
    /// 文本内容（单字符串，包含换行符）
    pub text: String,
    /// 光标位置（字符索引）
    pub cursor: usize,
    /// 选择起始位置
    pub selection_start: Option<usize>,
    /// 选择结束位置
    pub selection_end: Option<usize>,
    pub font_size: f32,
    pub font_family: String,
    pub font_weight: String,
    /// 行高倍数
    pub line_height: f32,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub is_readonly: bool,
    pub background_color: Option<Color>,
    pub foreground_color: Color,
    pub cursor_color: Color,
    pub selection_color: Color,
    pub placeholder: String,
    pub placeholder_color: Color,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
    /// 垂直滚动偏移
    pub scroll_y: f32,
    /// IME预编辑文本
    pub ime_preedit: Option<String>,
    cursor_visible: Cell<bool>,
}

impl Default for TextArea {
    fn default() -> Self {
        let theme = crate::theme::get_theme();
        Self {
            id: 0,
            x: 0.0,
            y: 0.0,
            width: 240.0,
            height: 120.0,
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
            font_size: 13.0,
            font_family: "sans-serif".to_string(),
            font_weight: "normal".to_string(),
            line_height: 1.4,
            is_focused: false,
            is_hovered: false,
            is_readonly: false,
            background_color: Some(theme.input_bg_normal),
            foreground_color: theme.input_fg_color,
            cursor_color: theme.input_cursor_color,
            selection_color: theme.input_selection_color,
            placeholder: "请输入内容...".to_string(),
            placeholder_color: theme.input_placeholder_color,
            border_width: None,
            border_color: None,
            border_radius: 4.0,
            scroll_y: 0.0,
            ime_preedit: None,
            cursor_visible: Cell::new(true),
        }
    }
}

impl TextArea {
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
        if self.is_readonly { return; }
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
        }
        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.insert(byte_idx, c);
        self.cursor += 1;
    }

    pub fn insert_newline(&mut self) {
        self.insert_char('\n');
    }

    pub fn backspace(&mut self) {
        if self.is_readonly || self.cursor == 0 { return; }
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
            return;
        }
        let byte_idx = self.char_index_to_byte(self.cursor - 1);
        self.text.remove(byte_idx);
        self.cursor -= 1;
    }

    pub fn delete(&mut self) {
        if self.is_readonly { return; }
        let char_count = self.text.chars().count();
        if self.cursor >= char_count { return; }
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
            return;
        }
        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.remove(byte_idx);
    }

    fn char_index_to_byte(&self, char_idx: usize) -> usize {
        self.text.char_indices()
            .nth(char_idx)
            .map(|(idx, _)| idx)
            .unwrap_or(self.text.len())
    }

    fn delete_selection(&mut self) {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end { (start, end) } else { (end, start) };
            let start_byte = self.char_index_to_byte(min);
            let end_byte = self.char_index_to_byte(max);
            self.text.drain(start_byte..end_byte);
            self.cursor = min;
        }
        self.selection_start = None;
        self.selection_end = None;
    }

    /// 获取文本行列表
    fn get_lines(&self) -> Vec<&str> {
        self.text.split('\n').collect()
    }

    /// 获取光标所在行和列
    fn cursor_line_col(&self) -> (usize, usize) {
        let text_before: String = self.text.chars().take(self.cursor).collect();
        let line = text_before.matches('\n').count();
        let last_newline = text_before.rfind('\n');
        let col = match last_newline {
            Some(idx) => text_before.len() - idx - 1,
            None => text_before.len(),
        };
        (line, col)
    }

    /// 计算内容总高度
    fn content_height(&self, render: &dyn Render) -> f32 {
        let lines = self.get_lines();
        let line_h = self.font_size * self.line_height;
        lines.len() as f32 * line_h
    }

    /// 更新滚动偏移，确保光标可见
    pub fn update_scroll(&self, render: &dyn Render) -> f32 {
        let (line, _) = self.cursor_line_col();
        let line_h = self.font_size * self.line_height;
        let cursor_y = line as f32 * line_h;
        let visible_h = self.height - self.padding_top - self.padding_bottom;

        let mut scroll = self.scroll_y;
        if cursor_y - scroll + line_h > visible_h {
            scroll = cursor_y + line_h - visible_h;
        }
        if cursor_y < scroll {
            scroll = cursor_y;
        }
        scroll.max(0.0)
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.is_focused = focused;
        if focused {
            self.cursor_visible.set(true);
        }
    }

    pub fn toggle_cursor(&self) {
        if self.is_focused {
            self.cursor_visible.set(!self.cursor_visible.get());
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

    /// 处理鼠标点击设置光标位置
    pub fn set_cursor_from_click(&mut self, click_x: f32, click_y: f32, render: &dyn Render) {
        let border_w = self.border_width.unwrap_or(1.0);
        let text_x = self.x + self.padding_left + border_w;
        let text_y = self.y + self.padding_top + border_w;
        let line_h = self.font_size * self.line_height;

        let relative_y = click_y - text_y + self.scroll_y;
        let line_idx = (relative_y / line_h).floor() as usize;
        let lines = self.get_lines();
        let line_idx = line_idx.min(lines.len().saturating_sub(1));

        let line_text = lines.get(line_idx).unwrap_or(&"");
        let relative_x = click_x - text_x;

        // 在该行内找到最近的位置
        let chars: Vec<char> = line_text.chars().collect();
        let mut best_pos = 0;
        let mut best_diff = relative_x.abs();

        for i in 0..=chars.len() {
            let text_before: String = chars.iter().take(i).collect();
            let width = render.get_text_width(&text_before, self.font_size);
            let diff = (relative_x - width).abs();
            if diff < best_diff {
                best_diff = diff;
                best_pos = i;
            }
        }

        // 将行内偏移转为全局字符索引
        let mut global_idx = 0;
        for (i, line) in lines.iter().enumerate() {
            if i == line_idx {
                global_idx += best_pos;
                break;
            }
            global_idx += line.chars().count() + 1; // +1 for '\n'
        }

        self.cursor = global_idx.min(self.text.chars().count());
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor > 0 { self.cursor -= 1; }
    }

    pub fn move_cursor_right(&mut self) {
        if self.cursor < self.text.chars().count() { self.cursor += 1; }
    }

    pub fn move_cursor_up(&mut self) {
        let (line, col) = self.cursor_line_col();
        if line > 0 {
            // 移到上一行同列位置
            let lines = self.get_lines();
            let prev_line_len = lines.get(line - 1).map(|l| l.chars().count()).unwrap_or(0);
            let new_col = col.min(prev_line_len);
            let mut new_idx = 0;
            for (i, l) in lines.iter().enumerate() {
                if i == line - 1 {
                    new_idx += new_col;
                    break;
                }
                new_idx += l.chars().count() + 1;
            }
            self.cursor = new_idx;
        }
    }

    pub fn move_cursor_down(&mut self) {
        let (line, col) = self.cursor_line_col();
        let lines = self.get_lines();
        if line < lines.len() - 1 {
            let next_line_len = lines.get(line + 1).map(|l| l.chars().count()).unwrap_or(0);
            let new_col = col.min(next_line_len);
            let mut new_idx = 0;
            for (i, l) in lines.iter().enumerate() {
                if i == line + 1 {
                    new_idx += new_col;
                    break;
                }
                new_idx += l.chars().count() + 1;
            }
            self.cursor = new_idx;
        }
    }

    pub fn move_cursor_home(&mut self) {
        let (line, _) = self.cursor_line_col();
        let lines = self.get_lines();
        let mut idx = 0;
        for (i, l) in lines.iter().enumerate() {
            if i == line { break; }
            idx += l.chars().count() + 1;
        }
        self.cursor = idx;
    }

    pub fn move_cursor_end(&mut self) {
        let (line, _) = self.cursor_line_col();
        let lines = self.get_lines();
        let mut idx = 0;
        for (i, l) in lines.iter().enumerate() {
            if i == line {
                idx += l.chars().count();
                break;
            }
            idx += l.chars().count() + 1;
        }
        self.cursor = idx;
    }

    pub fn get_selected_text(&self) -> Option<String> {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            if start == end { return None; }
            let (min, max) = if start < end { (start, end) } else { (end, start) };
            let selected: String = self.text.chars().skip(min).take(max - min).collect();
            if selected.is_empty() { None } else { Some(selected) }
        } else {
            None
        }
    }

    pub fn clear_selection(&mut self) {
        self.selection_start = None;
        self.selection_end = None;
    }
}

impl Widget for TextArea {
    fn render(&self, render: &mut dyn Render) {
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;

        if !self.visible { return; }

        let theme = crate::theme::get_theme();
        let actual_border_width = self.border_width.unwrap_or(1.0);

        // 背景
        let bg_color = if let Some(color) = self.background_color {
            Color::rgba(color.red, color.green, color.blue, self.opacity)
        } else {
            Color::rgba(theme.input_bg_normal.red, theme.input_bg_normal.green, theme.input_bg_normal.blue, self.opacity)
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if actual_border_width > 0.0 {
            let border_color = if self.is_focused {
                theme.input_border_focused
            } else if self.is_hovered {
                theme.input_border_hover
            } else {
                theme.input_border_normal
            };

            if radius > 0.0 {
                let outer_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let outer_rect = Rectangle::new_with_radius(
                    self.x as i32, self.y as i32,
                    self.width as i32, self.height as i32,
                    outer_radius,
                );
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = self.x + actual_border_width;
                let inner_y = self.y + actual_border_width;
                let inner_w = self.width - 2.0 * actual_border_width;
                let inner_h = self.height - 2.0 * actual_border_width;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_radius_val = (radius - actual_border_width).max(0.0);
                    let inner_radius = Radius::new_with_same(Unit::Px(inner_radius_val as i32));
                    let inner_rect = Rectangle::new_with_radius(
                        inner_x as i32, inner_y as i32,
                        inner_w as i32, inner_h as i32,
                        inner_radius,
                    );
                    let inner_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }
            } else {
                let outer_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = self.x + actual_border_width;
                let inner_y = self.y + actual_border_width;
                let inner_w = self.width - 2.0 * actual_border_width;
                let inner_h = self.height - 2.0 * actual_border_width;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32);
                    let inner_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }
            }
        } else {
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rounded_rect = Rectangle::new_with_radius(
                    self.x as i32, self.y as i32,
                    self.width as i32, self.height as i32,
                    rounded_radius,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(rounded_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color))))));
            } else {
                let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color))))));
            }
        }

        // 裁剪区域
        let clip_rect = Rect::new(
            self.x + actual_border_width,
            self.y + actual_border_width,
            self.width - 2.0 * actual_border_width,
            self.height - 2.0 * actual_border_width,
        );

        let line_h = self.font_size * self.line_height;
        let text_x = self.x + self.padding_left + actual_border_width;
        let text_start_y = self.y + self.padding_top + actual_border_width - self.scroll_y;

        // 渲染选中文本高亮
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end { (start, end) } else { (end, start) };
            let lines = self.get_lines();
            let mut char_offset = 0;
            for (line_idx, line) in lines.iter().enumerate() {
                let line_len = line.chars().count();
                let line_start = char_offset;
                let line_end = char_offset + line_len;

                // 计算该行与选择区域的交集
                let sel_start = min.max(line_start);
                let sel_end = max.min(line_end);

                if sel_start < sel_end {
                    let before: String = line.chars().take(sel_start - line_start).collect();
                    let sel_text: String = line.chars().skip(sel_start - line_start).take(sel_end - sel_start).collect();
                    let before_width = render.get_text_width(&before, self.font_size);
                    let sel_width = render.get_text_width(&sel_text, self.font_size);

                    let sel_y = text_start_y + line_idx as f32 * line_h;
                    let sel_rect = Rectangle::new(
                        (text_x + before_width) as i32,
                        sel_y as i32,
                        sel_width as i32,
                        line_h as i32,
                    );
                    let sel_draw_attr = DrawAttr {
                        stroke_attr: None,
                        fill_attr: Some(FillAttr { color_style: ColorStyle::Color(self.selection_color) }),
                        clip_mask: Some(clip_rect.clone()),
                        transform: None,
                    };
                    render.draw_shape(Shape::Rectangle(ShapeAttr(sel_rect, sel_draw_attr)));
                }

                char_offset += line_len + 1; // +1 for '\n'
            }
        }

        // 渲染文本行
        if self.text.is_empty() && self.ime_preedit.is_none() {
            // 占位符
            let placeholder_y = text_start_y;
            let font = Font::new(self.font_family.clone(), self.font_size);
            let mut text = Text::new(text_x as i32, placeholder_y as i32, self.placeholder.clone());
            text.font = font;
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.placeholder_color)))
                .clip_mask(clip_rect.clone());
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        } else {
            let lines = self.get_lines();
            let font = Font::new(self.font_family.clone(), self.font_size);
            for (line_idx, line) in lines.iter().enumerate() {
                if line.is_empty() && self.ime_preedit.is_none() { continue; }
                let line_y = text_start_y + line_idx as f32 * line_h;
                // 跳过不可见行
                if line_y + line_h < self.y + actual_border_width { continue; }
                if line_y > self.y + self.height - actual_border_width { break; }

                let mut line_text = line.to_string();
                // IME预编辑文本显示在光标行
                if let Some(ref preedit) = self.ime_preedit {
                    let (cursor_line, _) = self.cursor_line_col();
                    if line_idx == cursor_line {
                        let col = {
                            let text_before: String = line.chars().take(self.cursor - line.chars().take(self.cursor_line_col().0 * 999).count().min(line.chars().count())).collect();
                            0 // 简化：IME追加到行末
                        };
                        line_text.push_str(preedit);
                    }
                }

                let mut text_obj = Text::new(text_x as i32, line_y as i32, line_text);
                text_obj.font = font.clone();
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.foreground_color)))
                    .clip_mask(clip_rect.clone());
                render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
            }
        }

        // 渲染光标
        if self.is_focused {
            let (line, col) = self.cursor_line_col();
            let lines = self.get_lines();
            let line_text = lines.get(line).unwrap_or(&"");
            let text_before: String = line_text.chars().take(col).collect();
            let cursor_x = text_x + render.get_text_width(&text_before, self.font_size);
            let cursor_y = text_start_y + line as f32 * line_h;

            let color = if self.cursor_visible.get() {
                self.cursor_color
            } else {
                self.background_color.unwrap_or(theme.input_bg_normal)
            };

            let cursor_rect = Rectangle::new(
                cursor_x as i32,
                cursor_y as i32,
                2,
                line_h as i32,
            );
            let cursor_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr { color_style: ColorStyle::Color(color) }),
                clip_mask: Some(clip_rect),
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(cursor_rect, cursor_draw_attr)));
        }

        // 滚动条
        let content_h = self.content_height(render);
        let visible_h = self.height - self.padding_top - self.padding_bottom - 2.0 * actual_border_width;
        if content_h > visible_h {
            let scrollbar_w = 6.0;
            let scrollbar_x = self.x + self.width - scrollbar_w - 4.0;
            let track_h = visible_h;
            let thumb_h = (visible_h / content_h * track_h).max(20.0);
            let max_scroll = content_h - visible_h;
            let thumb_y = self.y + self.padding_top + actual_border_width + (self.scroll_y / max_scroll * (track_h - thumb_h));

            // 轨道
            let track_rect = Rectangle::new(scrollbar_x as i32, (self.y + self.padding_top + actual_border_width) as i32, scrollbar_w as i32, track_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(80, 80, 90, 60)))))));

            // 滑块
            let thumb_rect = Rectangle::new(scrollbar_x as i32, thumb_y as i32, scrollbar_w as i32, thumb_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(thumb_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(120, 120, 130)))))));
        }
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
