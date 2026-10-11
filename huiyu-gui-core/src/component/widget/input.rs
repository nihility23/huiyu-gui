//! 文本输入框控件模块
//! 提供单行/多行文本输入功能，支持光标管理、文本选择、IME输入、滚动和清除按钮

use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_graphics::rect::Rect;
use crate::component::widget::widget_trait::{Widget, parse_color};
use std::cell::Cell;

/// 文本输入框结构体
/// 一个功能完整的文本输入控件，支持文本编辑、光标移动、选择和IME输入
#[derive(Debug)]
pub struct Input {
    /// 输入框的唯一标识符
    pub id: i64,
    /// 输入框的x坐标位置
    pub x: f32,
    /// 输入框的y坐标位置
    pub y: f32,
    /// 输入框的宽度
    pub width: f32,
    /// 输入框的高度
    pub height: f32,
    /// 控件的不透明度（0-255）
    pub opacity: u8,
    /// 控件是否可见
    pub visible: bool,
    /// 左内边距
    pub padding_left: f32,
    /// 右内边距
    pub padding_right: f32,
    /// 上内边距
    pub padding_top: f32,
    /// 下内边距
    pub padding_bottom: f32,
    /// 当前输入的文本内容
    pub text: String,
    /// 光标位置（字符索引）
    pub cursor: usize,
    /// 选择起始位置（可选）
    pub selection_start: Option<usize>,
    /// 选择结束位置（可选）
    pub selection_end: Option<usize>,
    /// 文本对齐方式
    pub text_align: TextAlign,
    /// 字体大小
    pub font_size: f32,
    /// 字体家族名称
    pub font_family: String,
    /// 字体粗细
    pub font_weight: String,
    /// 是否获得焦点
    pub is_focused: bool,
    /// 鼠标是否悬停
    pub is_hovered: bool,
    /// 是否处于按下状态
    pub is_pressed: bool,
    /// 是否只读模式
    pub is_readonly: bool,
    /// 是否多行模式
    pub is_multiline: bool,
    /// 是否显示清除按钮
    pub is_clearable: bool,
    /// 是否正在拖拽选择文本
    pub is_dragging: bool,
    /// 拖拽开始时的光标位置
    pub drag_start_cursor: usize,
    /// 背景颜色（可选）
    pub background_color: Option<ColorStyle>,
    /// 前景（文本）颜色
    pub foreground_color: Color,
    /// 光标颜色
    pub cursor_color: Color,
    /// 选中文本的高亮颜色
    pub selection_color: Color,
    /// 占位符文本（无输入时显示）
    pub placeholder: String,
    /// 占位符文本颜色
    pub placeholder_color: Color,
    /// 占位符字体大小
    pub placeholder_font_size: f32,
    /// 占位符字体家族
    pub placeholder_font_family: String,
    /// 占位符字体粗细
    pub placeholder_font_weight: String,
    /// 前缀图标（可选）
    pub prefix_icon: Option<String>,
    /// 前缀图标宽度
    pub prefix_icon_width: f32,
    /// 前缀图标高度
    pub prefix_icon_height: f32,
    /// 后缀图标（可选）
    pub suffix_icon: Option<String>,
    /// 后缀图标宽度
    pub suffix_icon_width: f32,
    /// 后缀图标高度
    pub suffix_icon_height: f32,
    /// 光标是否可见（用于闪烁效果）
    cursor_visible: Cell<bool>,
    /// 光标闪烁帧计数器（每帧递增，达到 interval 时切换可见性）
    cursor_blink_counter: Cell<u32>,
    /// 光标闪烁间隔（帧数，约 530ms / 50ms = ~10帧）
    cursor_blink_interval: u32,
    /// 文本水平滚动偏移量
    pub scroll_offset: f32,
    /// IME预编辑文本（输入法组合中的文本）
    pub ime_preedit: Option<String>,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持颜色字符串解析）
    pub border_color: Option<String>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 悬停状态的背景颜色（可选）
    pub hover_bg_color: Option<String>,
    /// 悬停状态的边框颜色（可选）
    pub hover_border_color: Option<String>,
    /// 是否为密码模式（文本渲染为圆点）
    pub is_password: bool,
    /// 密码模式下是否显示明文
    pub show_password: bool,
    /// 是否禁用（不可聚焦、不可输入、外观变暗）
    pub is_disabled: bool,
    /// 最大字符数限制
    pub maxlength: Option<usize>,
    /// 最小字符数（校验指示）
    pub minlength: Option<usize>,
    /// 获得焦点瞬间的文本快照，用于失焦时判断内容是否改变以决定是否派发 @change
    pub text_on_focus: String,
}

/// 文本对齐方式枚举
/// 定义文本在输入框中的水平对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    /// 左对齐
    Left,
    /// 居中对齐
    Center,
    /// 右对齐
    Right,
}

impl Default for Input {
    fn default() -> Self {
        let theme = crate::theme::get_theme();
        Self {
            id: 0,
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 32.0,
            opacity: 255,
            visible: true,
            padding_left: 6.0,
            padding_right: 6.0,
            padding_top: 6.0,
            padding_bottom: 6.0,
            text: String::new(),
            cursor: 0,
            selection_start: None,
            selection_end: None,
            text_align: TextAlign::Left,
            font_size: 12.0,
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
            background_color: Some(ColorStyle::Color(theme.input_bg_normal)),
            foreground_color: theme.input_fg_color,
            cursor_color: theme.input_cursor_color,
            selection_color: theme.input_selection_color,
            placeholder: "Enter text...".to_string(),
            placeholder_color: theme.input_placeholder_color,
            placeholder_font_size: 12.0,
            placeholder_font_family: "sans-serif".to_string(),
            placeholder_font_weight: "normal".to_string(),
            prefix_icon: None,
            prefix_icon_width: 16.0,
            prefix_icon_height: 16.0,
            suffix_icon: None,
            suffix_icon_width: 16.0,
            suffix_icon_height: 16.0,
            cursor_visible: Cell::new(true),
            cursor_blink_counter: Cell::new(0),
            cursor_blink_interval: 10, // ~530ms at 50ms/frame
            scroll_offset: 0.0,
            ime_preedit: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            hover_bg_color: None,
            hover_border_color: None,
            is_password: false,
            show_password: false,
            is_disabled: false,
            maxlength: None,
            minlength: None,
            text_on_focus: String::new(),
        }
    }
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_text(&mut self, text: &str) {
        if let Some(max) = self.maxlength {
            let truncated: String = text.chars().take(max).collect();
            self.text = truncated;
            self.cursor = self.text.chars().count();
        } else {
            self.text = text.to_string();
            self.cursor = text.chars().count();
        }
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

        if let Some(max) = self.maxlength {
            if self.text.chars().count() >= max {
                return;
            }
        }

        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.insert(byte_idx, c);
        self.cursor += 1;
    }

    pub fn backspace(&mut self) {
        if self.is_readonly {
            return;
        }

        // 有非空选区先删选区，且必须置于「光标边界守卫」之前：当选区锚点落在文本
        // 开头（cursor==0）时，原先的 cursor==0 守卫会提前 return 导致选区删不掉。
        if self.has_nonempty_selection() {
            self.delete_selection();
            return;
        }

        if self.cursor == 0 {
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

        // 同 backspace：有非空选区先删选区，再判边界守卫。若光标处于文本末尾
        // （cursor>=char_count）且有选区，旧顺序会提前 return 使选区删不掉。
        if self.has_nonempty_selection() {
            self.delete_selection();
            return;
        }

        let char_count = self.text.chars().count();
        if self.cursor >= char_count {
            return;
        }

        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.remove(byte_idx);
    }

    /// 是否存在「非空」选区（起终点均已是 Some 且不相等）。空选区（start==end）不算。
    fn has_nonempty_selection(&self) -> bool {
        match (self.selection_start, self.selection_end) {
            (Some(s), Some(e)) => s != e,
            _ => false,
        }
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

    #[allow(dead_code)]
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
        let border_width = 1.0f32;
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
        let border_width = 1.0f32;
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
    
    pub fn start_drag_selection(&mut self, _render: &dyn huiyu_gui_graphics::render::Render) {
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
        
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        
        if !self.visible {
            return;
        }

        let theme = crate::theme::get_theme();

        let actual_border_width = self.border_width.unwrap_or(1.0);

        let bg_style: ColorStyle = if self.is_disabled {
            ColorStyle::Color(Color::rgba(theme.input_bg_disabled.red, theme.input_bg_disabled.green, theme.input_bg_disabled.blue, self.opacity))
        } else if self.is_hovered {
            if let Some(ref hover_bg) = self.hover_bg_color {
                crate::ui::gradient_util::resolve_paint(Some(hover_bg),
                    Color::rgba(theme.input_bg_hover.red, theme.input_bg_hover.green, theme.input_bg_hover.blue, self.opacity))
            } else {
                match &self.background_color {
                    Some(ColorStyle::Color(c)) => ColorStyle::Color(Color::rgba(c.red, c.green, c.blue, self.opacity)),
                    Some(cs) => cs.clone(),
                    None => ColorStyle::Color(Color::rgba(theme.input_bg_hover.red, theme.input_bg_hover.green, theme.input_bg_hover.blue, self.opacity)),
                }
            }
        } else {
            match &self.background_color {
                Some(ColorStyle::Color(c)) => ColorStyle::Color(Color::rgba(c.red, c.green, c.blue, self.opacity)),
                Some(cs) => cs.clone(),
                None => ColorStyle::Color(Color::rgba(theme.input_bg_normal.red, theme.input_bg_normal.green, theme.input_bg_normal.blue, self.opacity)),
            }
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if actual_border_width > 0.0 {
            // 统一使用外层+内层矩形方案，避免整数截断和 stroke 毛边问题
            // 边框 ColorStyle：border-color / hover-border-color 为 Option<String>，支持纯色与 linear-gradient 渐变。
            // 采用外层(边框)+内层(背景)矩形方案，渐变按外层矩形包围盒计算，在边框环带上自然呈现。
            let border_style = if self.is_disabled {
                ColorStyle::Color(theme.input_border_disabled)
            } else if self.border_color.is_some() {
                crate::ui::gradient_util::resolve_paint(self.border_color.as_ref(), theme.input_border_normal)
            } else if self.minlength.map_or(false, |min| self.text.chars().count() < min) {
                ColorStyle::Color(theme.input_border_error)
            } else if self.is_focused {
                ColorStyle::Color(theme.input_border_focused)
            } else if self.is_hovered {
                crate::ui::gradient_util::resolve_paint(self.hover_border_color.as_ref(), theme.input_border_hover)
            } else {
                ColorStyle::Color(theme.input_border_normal)
            };

            if radius > 0.0 {
                // 有圆角：外层圆角矩形（边框色）+ 内层圆角矩形（背景色）
                let outer_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let outer_rect = Rectangle::new_with_radius(
                    self.x as i32, self.y as i32,
                    self.width as i32, self.height as i32,
                    outer_radius,
                );
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(border_style.clone()));
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(outer_rect, outer_draw_attr)));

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
                    .fill_attr(FillAttr::new().color_style(bg_style.clone()));
                    render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(inner_rect, inner_draw_attr)));
                }
            } else {
                // 无圆角：外层矩形（边框色）+ 内层矩形（背景色）
                let outer_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(border_style));
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = self.x + actual_border_width;
                let inner_y = self.y + actual_border_width;
                let inner_w = self.width - 2.0 * actual_border_width;
                let inner_h = self.height - 2.0 * actual_border_width;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32);
                    let inner_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(bg_style.clone()));
                    render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(inner_rect, inner_draw_attr)));
                }
            }
        } else {
            // 无边框：直接填充背景
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rounded_rect = Rectangle::new_with_radius(
                    self.x as i32, self.y as i32,
                    self.width as i32, self.height as i32,
                    rounded_radius,
                );
                let bg_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style.clone()));
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(rounded_rect, bg_draw_attr)));
            } else {
                let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                let bg_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style.clone()));
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(bg_rect, bg_draw_attr)));
            }
        }

        let text_x = self.x + self.padding_left + actual_border_width - self.scroll_offset;
        let text_y = self.y + (self.height - self.font_size) / 2.0;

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
            let placeholder_y = self.y + (self.height - self.placeholder_font_size) / 2.0;
            let font = Font::new(self.placeholder_font_family.clone(), self.placeholder_font_size);
            let mut text = Text::new(text_x as i32, placeholder_y as i32, self.placeholder.clone());
            text.font = font;
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.placeholder_color)))
                .clip_mask(clip_rect.clone());
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        } else {
            let font = Font::new(self.font_family.clone(), self.font_size);
            let display_text = if self.is_password && !self.show_password {
                "\u{2022}".repeat(self.text.chars().count())
            } else {
                self.text.clone()
            };
            let fg_color = if self.is_disabled {
                theme.input_fg_disabled
            } else {
                self.foreground_color
            };
            let mut text = Text::new(text_x as i32, text_y as i32, display_text);
            text.font = font.clone();
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg_color)))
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
        // 悬停或聚焦时才显示清除按钮（与 is_clear_button_clicked 命中判定配合）
        if !self.is_clearable || self.is_disabled || self.text.is_empty() {
            return;
        }
        if !self.is_hovered && !self.is_focused {
            return;
        }

        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;

        let theme = crate::theme::get_theme();

        let clear_btn_size = 16.0f32;
        let clear_btn_x = self.x + self.width - clear_btn_size - 8.0;
        let clear_btn_y = self.y + (self.height - clear_btn_size) / 2.0;

        // 背景圆形按钮
        let clear_bg_color = theme.input_clear_button_bg;
        let bg_circle = huiyu_gui_graphics::basic_shape::circle::Circle::new(
            clear_btn_x + clear_btn_size / 2.0,
            clear_btn_y + clear_btn_size / 2.0,
            clear_btn_size / 2.0,
        );
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(clear_bg_color)));
        render.draw_shape(Shape::Circle(huiyu_gui_graphics::shape::ShapeAttr(bg_circle, bg_draw_attr)));

        // × 图标：两条对角线
        let x_color = theme.input_clear_x_color;
        let line_width = 1.6f32;
        let pad = 4.5f32;
        let x_draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(line_width as u32).color_style(ColorStyle::Color(x_color)));

        let diag1 = Line {
            p1: Point::new((clear_btn_x + pad) as i32, (clear_btn_y + pad) as i32),
            p2: Point::new((clear_btn_x + clear_btn_size - pad) as i32, (clear_btn_y + clear_btn_size - pad) as i32),
            width: line_width,
            color: x_color,
        };
        render.draw_shape(Shape::Line(huiyu_gui_graphics::shape::ShapeAttr(diag1, x_draw_attr.clone())));

        let diag2 = Line {
            p1: Point::new((clear_btn_x + clear_btn_size - pad) as i32, (clear_btn_y + pad) as i32),
            p2: Point::new((clear_btn_x + pad) as i32, (clear_btn_y + clear_btn_size - pad) as i32),
            width: line_width,
            color: x_color,
        };
        render.draw_shape(Shape::Line(huiyu_gui_graphics::shape::ShapeAttr(diag2, x_draw_attr)));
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
        if !self.is_focused || self.is_disabled {
            return;
        }

        let theme = crate::theme::get_theme();
        
        let border_width = 1.0f32;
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
        
        let color = if self.is_focused && self.cursor_visible.get() {
            self.cursor_color
        } else {
            self.background_color.clone().unwrap_or(ColorStyle::Color(theme.input_bg_normal)).unwrap_or_color(theme.input_bg_normal)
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
    
    /// 帧同步驱动光标闪烁，由 tick_loading_widgets 每帧调用
    /// 返回 true 表示光标可见性发生了变化
    pub fn tick_cursor(&self) -> bool {
        if !self.is_focused || self.is_disabled {
            return false;
        }
        let count = self.cursor_blink_counter.get() + 1;
        if count >= self.cursor_blink_interval {
            self.cursor_blink_counter.set(0);
            self.cursor_visible.set(!self.cursor_visible.get());
            return true;
        }
        self.cursor_blink_counter.set(count);
        false
    }
    
    pub fn is_cursor_visible(&self) -> bool {
        self.cursor_visible.get()
    }
    
    pub fn set_focused(&mut self, focused: bool) {
        // 由未聚焦转为聚焦时，快照当前文本，供失焦时判断内容是否改变（决定是否派发 @change）
        if focused && !self.is_focused {
            self.text_on_focus = self.text.clone();
        }
        self.is_focused = focused;
        if focused {
            self.cursor_visible.set(true);
            self.cursor_blink_counter.set(0);
        } else {
            // 失焦时隐藏光标
            self.cursor_visible.set(false);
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            // DSL 构建期以 `value:` 书写初值，`{{}}` 动态绑定推送亦走 "value"，与 "text" 同义
            "text" | "value" => {
                self.text = value.to_string();
                self.cursor = value.chars().count();
            }
            "placeholder" => self.placeholder = value.to_string(),
            "color" => {
                if let Some(c) = parse_color(value) {
                    self.foreground_color = c;
                }
            }
            "background-color" => self.background_color = crate::ui::gradient_util::parse_color_style(value),
            "border-color" => self.border_color = Some(value.to_string()),
            "font-size" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.font_size = v;
                }
            }
            "password" => self.is_password = value == "true",
            "show-password" => self.show_password = value == "true",
            "disabled" => {
                self.is_disabled = value == "true";
                if self.is_disabled {
                    self.is_focused = false;
                    self.is_hovered = false;
                    self.is_pressed = false;
                }
            }
            "maxlength" => {
                if let Ok(v) = value.parse::<usize>() {
                    self.maxlength = Some(v);
                }
            }
            "minlength" => {
                if let Ok(v) = value.parse::<usize>() {
                    self.minlength = Some(v);
                }
            }
            _ => {}
        }
    }
}
