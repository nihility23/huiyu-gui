//! 日期选择器模块
//! 提供弹出式日期选择器，支持年月日选择

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use crate::component::widget::widget_trait::Widget;

const WEEKDAYS: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];
const MONTH_NAMES: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];

/// 日期选择器组件
pub struct DatePicker {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 当前显示的年份
    pub year: i32,
    /// 当前显示的月份 (1-12)
    pub month: u32,
    /// 选中的日期
    pub selected_day: Option<u32>,
    /// 今天的年月日
    pub today_year: i32,
    pub today_month: u32,
    pub today_day: u32,
    /// 是否展开日历面板
    pub is_expanded: bool,
    /// 输入框文本
    pub display_text: String,
    /// 鼠标悬停状态
    pub is_hovered: bool,
    /// 日历面板中悬停的日期索引
    pub hovered_cell: Option<usize>,
    /// 日历面板中悬停的月份切换按钮
    pub hover_prev_month: bool,
    pub hover_next_month: bool,
    /// 边框圆角
    pub border_radius: f32,
}

impl DatePicker {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let (ty, tm, td) = Self::today();
        Self {
            x, y, width, height,
            year: ty,
            month: tm,
            selected_day: None,
            today_year: ty,
            today_month: tm,
            today_day: td,
            is_expanded: false,
            display_text: String::new(),
            is_hovered: false,
            hovered_cell: None,
            hover_prev_month: false,
            hover_next_month: false,
            border_radius: 4.0,
        }
    }

    fn today() -> (i32, u32, u32) {
        let now = std::time::SystemTime::now();
        let duration = now.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        let days = duration.as_secs() / 86400;
        Self::days_to_date(days as i32)
    }

    fn days_to_date(days: i32) -> (i32, u32, u32) {
        let mut y = 1970;
        let mut remaining = days;
        loop {
            let days_in_year = if Self::is_leap_year(y) { 366 } else { 365 };
            if remaining < days_in_year { break; }
            remaining -= days_in_year;
            y += 1;
        }
        let leap = Self::is_leap_year(y);
        let month_days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        let mut m = 0;
        for &md in &month_days {
            if remaining < md { break; }
            remaining -= md;
            m += 1;
        }
        (y, (m + 1) as u32, (remaining + 1) as u32)
    }

    fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    fn days_in_month(year: i32, month: u32) -> u32 {
        match month {
            1|3|5|7|8|10|12 => 31,
            4|6|9|11 => 30,
            2 => if Self::is_leap_year(year) { 29 } else { 28 },
            _ => 0,
        }
    }

    fn first_day_of_month(year: i32, month: u32) -> u32 {
        let m = month as i32;
        let y = if m < 3 { year - 1 } else { year };
        let adjusted_m = if m < 3 { m + 12 } else { m };
        let k = y % 100;
        let j = y / 100;
        let day = (1 + 13 * (adjusted_m + 1) / 5 + k + k / 4 + j / 4 + 5 * j) % 7;
        ((day + 6) % 7) as u32
    }

    /// 获取选中的日期字符串
    pub fn get_selected_date(&self) -> Option<String> {
        self.selected_day.map(|d| format!("{}-{:02}-{:02}", self.year, self.month, d))
    }

    /// 处理点击，返回是否状态变化
    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        // 点击输入框区域 - 切换展开
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height {
            if !self.is_expanded {
                self.is_expanded = true;
                return true;
            }
        }

        if !self.is_expanded { return false; }

        let panel_y = self.y + self.height + 4.0;
        let panel_h = 240.0;
        let panel_w = self.width.max(240.0);
        let panel_x = self.x;

        // 点击面板外关闭
        if mx < panel_x || mx > panel_x + panel_w || my < panel_y || my > panel_y + panel_h {
            self.is_expanded = false;
            return true;
        }

        let header_h = 28.0;
        let weekday_h = 22.0;

        // 月份切换按钮
        let btn_size = 20.0;
        let btn_y = panel_y + (header_h - btn_size) / 2.0;
        if my >= btn_y && my <= btn_y + btn_size {
            if mx >= panel_x + 8.0 && mx <= panel_x + 8.0 + btn_size {
                // 上一月
                if self.month == 1 {
                    self.month = 12;
                    self.year -= 1;
                } else {
                    self.month -= 1;
                }
                self.selected_day = None;
                return true;
            }
            if mx >= panel_x + panel_w - btn_size - 8.0 && mx <= panel_x + panel_w - 8.0 {
                // 下一月
                if self.month == 12 {
                    self.month = 1;
                    self.year += 1;
                } else {
                    self.month += 1;
                }
                self.selected_day = None;
                return true;
            }
        }

        // 日期单元格点击
        let cell_start_y = panel_y + header_h + weekday_h;
        let cell_h = (panel_h - header_h - weekday_h) / 6.0;
        let cell_w = panel_w / 7.0;

        if my >= cell_start_y {
            let row = ((my - cell_start_y) / cell_h) as usize;
            let col = ((mx - panel_x) / cell_w) as usize;
            if row < 6 && col < 7 {
                let cell_index = row * 7 + col;
                let first_day = Self::first_day_of_month(self.year, self.month) as usize;
                let days_in_month = Self::days_in_month(self.year, self.month);
                let prev_month_days = Self::days_in_month(
                    if self.month == 1 { self.year - 1 } else { self.year },
                    if self.month == 1 { 12 } else { self.month - 1 }
                );

                let day: u32 = if cell_index < first_day {
                    // 上月日期
                    prev_month_days as u32 - first_day as u32 + cell_index as u32 + 1
                } else if cell_index >= first_day + days_in_month as usize {
                    // 下月日期
                    (cell_index - first_day - days_in_month as usize) as u32 + 1
                } else {
                    // 当月日期
                    let d = (cell_index - first_day + 1) as u32;
                    self.selected_day = Some(d);
                    self.display_text = format!("{}-{:02}-{:02}", self.year, self.month, d);
                    self.is_expanded = false;
                    return true;
                };
                return false;
            }
        }

        false
    }

    /// 处理鼠标移动
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        let was_hovered = self.is_hovered;
        self.is_hovered = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;

        if !self.is_expanded {
            return was_hovered != self.is_hovered;
        }

        let panel_y = self.y + self.height + 4.0;
        let panel_h = 240.0;
        let panel_w = self.width.max(240.0);
        let panel_x = self.x;

        // 月份按钮 hover
        let btn_size = 20.0;
        let btn_y = panel_y + (28.0 - btn_size) / 2.0;
        self.hover_prev_month = my >= btn_y && my <= btn_y + btn_size && mx >= panel_x + 8.0 && mx <= panel_x + 8.0 + btn_size;
        self.hover_next_month = my >= btn_y && my <= btn_y + btn_size && mx >= panel_x + panel_w - btn_size - 8.0 && mx <= panel_x + panel_w - 8.0;

        // 日期单元格 hover
        let old_hovered = self.hovered_cell;
        self.hovered_cell = None;
        let cell_start_y = panel_y + 28.0 + 22.0;
        let cell_h = (panel_h - 28.0 - 22.0) / 6.0;
        let cell_w = panel_w / 7.0;

        if my >= cell_start_y && mx >= panel_x && mx <= panel_x + panel_w && my <= panel_y + panel_h {
            let row = ((my - cell_start_y) / cell_h) as usize;
            let col = ((mx - panel_x) / cell_w) as usize;
            if row < 6 && col < 7 {
                self.hovered_cell = Some(row * 7 + col);
            }
        }

        old_hovered != self.hovered_cell || was_hovered != self.is_hovered
    }
}

impl Widget for DatePicker {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 输入框
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);
        let half_bw = 1.0;
        let (path_x, path_y, path_w, path_h, path_r) = if radius > 0.0 {
            (self.x + half_bw, self.y + half_bw, self.width - half_bw * 2.0, self.height - half_bw * 2.0, (radius - half_bw).max(0.0))
        } else {
            (self.x, self.y, self.width, self.height, 0.0)
        };

        let bg_color = Color::rgb(50, 50, 58);
        let border_color = if self.is_expanded {
            theme.primary_color
        } else if self.is_hovered {
            theme.input_border_hover
        } else {
            theme.input_border_normal
        };

        if radius > 0.0 {
            let rounded_rect = Rectangle::new_with_radius(path_x as i32, path_y as i32, path_w as i32, path_h as i32, Radius::new_with_same(Unit::Px(path_r as i32)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rounded_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)))
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border_color))))));
        } else {
            let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color))))));
        }

        // 输入框文本
        let text = if self.display_text.is_empty() {
            format!("{}/{}", self.year, self.month)
        } else {
            self.display_text.clone()
        };
        let font_size = 12.0;
        let text_color = if self.display_text.is_empty() { Color::rgb(120, 120, 130) } else { Color::rgb(210, 210, 220) };
        let text_x = self.x + 8.0;
        let text_y = self.y + (self.height - font_size) / 2.0;
        let text_shape = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        render.draw_shape(Shape::Text(ShapeAttr(text_shape,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));

        // 日历图标
        let icon_text = "📅";
        let icon_x = self.x + self.width - 24.0;
        let icon_y = self.y + (self.height - 12.0) / 2.0;
        let icon_shape = Text::new(icon_x as i32, icon_y as i32, icon_text.to_string())
            .with_font(Font::new(theme.font_family.clone(), 12.0));
        render.draw_shape(Shape::Text(ShapeAttr(icon_shape,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(160, 160, 175)))))));

        // 展开的日历面板
        if self.is_expanded {
            let panel_w = self.width.max(240.0);
            let panel_h = 240.0;
            let panel_x = self.x;
            let panel_y = self.y + self.height + 4.0;

            // 面板背景
            let panel_rect = Rectangle::new_with_radius(panel_x as i32, panel_y as i32, panel_w as i32, panel_h as i32, Radius::new_with_same(Unit::Px(6)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(panel_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(45, 45, 55))))
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(Color::rgb(70, 70, 82)))))));

            // 头部：年月 + 切换按钮
            let header_h = 28.0;
            let header_text = format!("{}年{}", self.year, MONTH_NAMES[self.month as usize - 1]);
            let header_font_size = 13.0;
            let header_text_width = render.get_text_width(&header_text, header_font_size);
            let header_text_x = panel_x + (panel_w - header_text_width) / 2.0;
            let header_text_y = panel_y + (header_h - header_font_size) / 2.0;
            let header_shape = Text::new(header_text_x as i32, header_text_y as i32, header_text)
                .with_font(Font::new(theme.font_family.clone(), header_font_size));
            render.draw_shape(Shape::Text(ShapeAttr(header_shape,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 235)))))));

            // 月份切换按钮
            let btn_size = 20.0;
            let btn_y = panel_y + (header_h - btn_size) / 2.0;
            let prev_color = if self.hover_prev_month { Color::rgb(80, 80, 95) } else { Color::rgb(60, 60, 72) };
            let prev_rect = Rectangle::new_with_radius((panel_x + 8.0) as i32, btn_y as i32, btn_size as i32, btn_size as i32, Radius::new_with_same(Unit::Px(3)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(prev_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(prev_color))))));
            let prev_text = Text::new((panel_x + 14.0) as i32, (btn_y + (btn_size - 12.0) / 2.0) as i32, "<".to_string())
                .with_font(Font::new(theme.font_family.clone(), 12.0));
            render.draw_shape(Shape::Text(ShapeAttr(prev_text,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(180, 180, 195)))))));

            let next_color = if self.hover_next_month { Color::rgb(80, 80, 95) } else { Color::rgb(60, 60, 72) };
            let next_rect = Rectangle::new_with_radius((panel_x + panel_w - btn_size - 8.0) as i32, btn_y as i32, btn_size as i32, btn_size as i32, Radius::new_with_same(Unit::Px(3)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(next_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(next_color))))));
            let next_text = Text::new((panel_x + panel_w - btn_size - 2.0) as i32, (btn_y + (btn_size - 12.0) / 2.0) as i32, ">".to_string())
                .with_font(Font::new(theme.font_family.clone(), 12.0));
            render.draw_shape(Shape::Text(ShapeAttr(next_text,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(180, 180, 195)))))));

            // 星期标题
            let weekday_h = 22.0;
            let cell_w = panel_w / 7.0;
            let weekday_font_size = 10.0;
            let weekday_y = panel_y + header_h + (weekday_h - weekday_font_size) / 2.0;
            for (i, &day_name) in WEEKDAYS.iter().enumerate() {
                let day_x = panel_x + (i as f32) * cell_w + (cell_w - weekday_font_size * 0.6) / 2.0;
                let day_text = Text::new(day_x as i32, weekday_y as i32, day_name.to_string())
                    .with_font(Font::new(theme.font_family.clone(), weekday_font_size));
                render.draw_shape(Shape::Text(ShapeAttr(day_text,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(140, 140, 160)))))));
            }

            // 日期单元格
            let cell_start_y = panel_y + header_h + weekday_h;
            let cell_h = (panel_h - header_h - weekday_h) / 6.0;
            let day_font_size = 11.0;
            let first_day = Self::first_day_of_month(self.year, self.month) as usize;
            let days_in_month = Self::days_in_month(self.year, self.month);
            let prev_month_days = Self::days_in_month(
                if self.month == 1 { self.year - 1 } else { self.year },
                if self.month == 1 { 12 } else { self.month - 1 }
            );

            for row in 0..6 {
                for col in 0..7 {
                    let cell_index = row * 7 + col;
                    let cell_x = panel_x + (col as f32) * cell_w;
                    let cell_y_pos = cell_start_y + (row as f32) * cell_h;

                    // 计算日期
                    let (day, is_current_month) = if cell_index < first_day {
                        (prev_month_days as u32 - first_day as u32 + cell_index as u32 + 1, false)
                    } else if cell_index >= first_day + days_in_month as usize {
                        ((cell_index - first_day - days_in_month as usize) as u32 + 1, false)
                    } else {
                        ((cell_index - first_day + 1) as u32, true)
                    };

                    let is_today = is_current_month && day == self.today_day && self.month == self.today_month && self.year == self.today_year;
                    let is_selected = is_current_month && Some(day) == self.selected_day;
                    let is_hovered = self.hovered_cell == Some(cell_index);

                    // 单元格背景
                    if is_selected {
                        let sel_rect = Rectangle::new(cell_x as i32, cell_y_pos as i32, cell_w as i32, cell_h as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(sel_rect,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color))))));
                    } else if is_today {
                        let today_rect = Rectangle::new(cell_x as i32, cell_y_pos as i32, cell_w as i32, cell_h as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(today_rect,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(70, 110, 180)))))));
                    } else if is_hovered && is_current_month {
                        let hover_rect = Rectangle::new(cell_x as i32, cell_y_pos as i32, cell_w as i32, cell_h as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(hover_rect,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(60, 60, 72)))))));
                    }

                    // 日期文字
                    let text_color = if is_selected || is_today {
                        Color::rgb(255, 255, 255)
                    } else if is_current_month {
                        Color::rgb(200, 200, 215)
                    } else {
                        Color::rgb(90, 90, 100)
                    };

                    let day_str = day.to_string();
                    let text_x = cell_x + (cell_w - day_str.len() as f32 * day_font_size * 0.6) / 2.0;
                    let text_y = cell_y_pos + (cell_h - day_font_size) / 2.0;
                    let day_text = Text::new(text_x as i32, text_y as i32, day_str)
                        .with_font(Font::new(theme.font_family.clone(), day_font_size));
                    render.draw_shape(Shape::Text(ShapeAttr(day_text,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
                }
            }
        }
    }

    fn set_position(&mut self, x: f32, y: f32) { self.x = x; self.y = y; }
    fn set_size(&mut self, width: f32, height: f32) { self.width = width; self.height = height; }
    fn get_position(&self) -> (f32, f32) { (self.x, self.y) }
    fn get_size(&self) -> (f32, f32) { (self.width, self.height) }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
}
