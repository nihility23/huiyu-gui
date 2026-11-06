//! 日历控件模块
//! 提供日历组件，支持月份切换、日期选择和日期范围高亮

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;
use std::cell::{Cell, RefCell};

/// 星期标题行
const WEEKDAYS: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];

/// 日历控件结构体
/// 提供月视图日历，支持日期选择和月份前后切换
pub struct Calendar {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 当前显示的年份
    pub year: i32,
    /// 当前显示的月份（1-12）
    pub month: u32,
    /// 选中的日期（日，1-31），None 表示未选中
    pub selected_day: Option<u32>,
    /// 是否允许清除选中日期（DSL `clearable: true` 开启，默认关闭）
    pub clearable: bool,
    /// 今天的年份
    pub today_year: i32,
    /// 今天的月份（1-12）
    pub today_month: u32,
    /// 今天的日期
    pub today_day: u32,
    /// 星期起始日（0=周日，1=周一）
    pub first_day_of_week: u32,
    /// 头部高度
    pub header_height: f32,
    /// 星期标题行高度
    pub weekday_height: f32,
    /// 日期单元格高度
    pub cell_height: f32,
    /// 头部背景颜色
    pub header_bg_color: Color,
    /// 星期标题背景颜色
    pub weekday_bg_color: Color,
    /// 日期单元格背景颜色
    pub cell_bg_color: Color,
    /// 悬停日期单元格背景颜色
    pub cell_hover_bg_color: Color,
    /// 选中日期背景颜色
    pub selected_bg_color: Color,
    /// 今天日期背景颜色
    pub today_bg_color: Color,
    /// 头部文字颜色
    pub header_text_color: Color,
    /// 星期标题文字颜色
    pub weekday_text_color: Color,
    /// 日期文字颜色
    pub day_text_color: Color,
    /// 非当月日期文字颜色
    pub other_month_text_color: Color,
    /// 选中日期文字颜色
    pub selected_text_color: Color,
    /// 今天日期文字颜色
    pub today_text_color: Color,
    /// 鼠标悬停的日期单元格索引（0-41）
    pub hovered_cell: Option<usize>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 缓存的网格数据（避免每帧重新计算）
    cached_grid: RefCell<Vec<(i32, u32, u32, bool)>>,
    /// 缓存对应的年份（用于判断缓存是否过期）
    cached_year: Cell<i32>,
    /// 缓存对应的月份
    cached_month: Cell<u32>,
    /// 缓存的日期数字文本宽度（1-31 各数字的宽度）
    day_text_widths: RefCell<[f32; 31]>,
    /// 日期文本宽度是否已计算
    day_widths_computed: Cell<bool>,
    /// 本次交互是否由用户点 × 清除了选中值（供事件派发层取用空值 @change）
    pending_clear: bool,
}

/// Calendar 点击命中头部「下一月」区域的哨兵日号（合法日号只到 31）
const HIT_NEXT_MONTH: u32 = 32;
/// Calendar 点击命中头部清除按钮的哨兵日号
const HIT_CLEAR: u32 = 33;
/// 头部清除按钮（×）边长与距「下一月」按钮带的间隙
const CLEAR_SIZE: f32 = 16.0;
const CLEAR_GAP: f32 = 4.0;

impl Calendar {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let (today_year, today_month, today_day) = Self::today();

        Self {
            x, y, width, height,
            year: today_year,
            month: today_month,
            selected_day: None,
            clearable: false,
            today_year,
            today_month,
            today_day,
            first_day_of_week: 0, // 周日开始
            header_height: 28.0,
            weekday_height: 22.0,
            cell_height: 0.0, // 自动计算
            header_bg_color: Color::rgb(55, 55, 65),
            weekday_bg_color: Color::rgb(50, 50, 58),
            cell_bg_color: Color::rgb(45, 45, 52),
            cell_hover_bg_color: Color::rgb(60, 60, 72),
            selected_bg_color: Color::rgb(100, 150, 250),
            today_bg_color: Color::rgb(80, 120, 200),
            header_text_color: Color::rgb(230, 230, 235),
            weekday_text_color: Color::rgb(160, 160, 175),
            day_text_color: Color::rgb(210, 210, 220),
            other_month_text_color: Color::rgb(90, 90, 100),
            selected_text_color: Color::rgb(255, 255, 255),
            today_text_color: Color::rgb(255, 255, 255),
            hovered_cell: None,
            border_radius: 0.0,
            cached_grid: RefCell::new(Vec::new()),
            cached_year: Cell::new(0),
            cached_month: Cell::new(0),
            day_text_widths: RefCell::new([0.0; 31]),
            day_widths_computed: Cell::new(false),
            pending_clear: false,
        }
    }

    /// 获取今天的日期
    fn today() -> (i32, u32, u32) {
        // 使用简单方式获取当前日期
        let now = crate::common::time_compat::SystemTime::now();
        let duration = now.duration_since(crate::common::time_compat::UNIX_EPOCH).unwrap_or_default();
        let secs = duration.as_secs();
        // 简单计算：从1970-01-01开始
        let days = secs / 86400;
        let (y, m, d) = Self::days_to_date(days as i32);
        (y, m, d)
    }

    /// 将自1970-01-01以来的天数转换为年月日
    fn days_to_date(days: i32) -> (i32, u32, u32) {
        let mut y = 1970;
        let mut remaining = days;

        loop {
            let days_in_year = if Self::is_leap_year(y) { 366 } else { 365 };
            if remaining < days_in_year {
                break;
            }
            remaining -= days_in_year;
            y += 1;
        }

        let leap = Self::is_leap_year(y);
        let month_days = [
            31, if leap { 29 } else { 28 }, 31, 30, 31, 30,
            31, 31, 30, 31, 30, 31,
        ];

        let mut m = 0u32;
        for &md in &month_days {
            if remaining < md {
                break;
            }
            remaining -= md;
            m += 1;
        }

        (y, m + 1, (remaining + 1) as u32)
    }

    /// 判断是否闰年
    fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// 获取指定月份的天数
    fn days_in_month(year: i32, month: u32) -> u32 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => if Self::is_leap_year(year) { 29 } else { 28 },
            _ => 0,
        }
    }

    /// 获取指定月份第一天是星期几（0=周日）
    fn first_day_of_month(year: i32, month: u32) -> u32 {
        // 使用 Zeller 公式变体
        let m = month as i32;
        let y = if m < 3 { year - 1 } else { year };
        let adjusted_m = if m < 3 { m + 12 } else { m };
        let day_of_week = (1 + 13 * (adjusted_m + 1) / 5 + y + y / 4 - y / 100 + y / 400) % 7;
        day_of_week as u32
    }

    /// 切换到上一个月
    pub fn prev_month(&mut self) {
        if self.month == 1 {
            self.month = 12;
            self.year -= 1;
        } else {
            self.month -= 1;
        }
        self.selected_day = None;
    }

    /// 切换到下一个月
    pub fn next_month(&mut self) {
        if self.month == 12 {
            self.month = 1;
            self.year += 1;
        } else {
            self.month += 1;
        }
        self.selected_day = None;
    }

    /// 选中指定日期
    pub fn select_day(&mut self, day: u32) {
        if day >= 1 && day <= Self::days_in_month(self.year, self.month) {
            self.selected_day = Some(day);
        }
    }

    /// 是否已有可清除的选中值
    pub fn has_value(&self) -> bool {
        self.selected_day.is_some()
    }

    /// 清空选中日期。
    /// 注意：与 `prev_month`/`next_month` 不同，本方法不触发翻月；也不记 `pending_clear`，
    /// 因为程序化调用（事件回调里 `clear()`）不应自己补发 @change，否则会形同重入。
    pub fn clear(&mut self) {
        self.selected_day = None;
    }

    /// 取走并复位「用户点 × 清除」标志：清除后 `get_selected_date()` 返回 None，
    /// 沿用「有选中值才派发 @change」的旧口径就会出现“点了 ×、界面清空了、
    /// 但绑定/业务侧不知道”的断层，故需要一个不依赖选中值的显式冒泡通道。
    /// 返回 Some("") 表示应派发一次空值 @change。
    pub fn take_pending_change(&mut self) -> Option<String> {
        if self.pending_clear {
            self.pending_clear = false;
            Some(String::new())
        } else {
            None
        }
    }

    /// 头部清除按钮几何 (x, y, size)；`clearable` 未开启或无选中值时返回 None。
    /// 位于「下一月」按钮带左侧，绘制与命中共用此处，保证看到就能点到。
    /// 不要求悬停才显示（与 DatePicker 有别）：Calendar 本身就是一个展开的大面板，
    /// 且没有控件级 hover 字段，要求悬停反而会让触屏无处可点。
    fn clear_rect(&self) -> Option<(f32, f32, f32)> {
        if !self.clearable || !self.has_value() {
            return None;
        }
        let cell_width = self.width / 7.0;
        let x = self.x + self.width - cell_width - CLEAR_GAP - CLEAR_SIZE;
        let y = self.y + (self.header_height - CLEAR_SIZE) / 2.0;
        Some((x, y, CLEAR_SIZE))
    }

    /// 点击是否落在头部清除按钮上
    pub fn is_clear_button_clicked(&self, mx: f32, my: f32) -> bool {
        match self.clear_rect() {
            Some((x, y, size)) => mx >= x && mx <= x + size && my >= y && my <= y + size,
            None => false,
        }
    }

    /// 绘制 ×：圆形底 + 两条对角线，与 Input / DatePicker 的 clearable 共用同一套视觉与色位。
    fn render_clear_button(&self, render: &mut dyn Render) {
        let (bx, by, size) = match self.clear_rect() {
            Some(r) => r,
            None => return,
        };

        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_graphics::basic_shape::circle::Circle;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;

        let theme = crate::theme::get_theme();

        let bg_circle = Circle::new(bx + size / 2.0, by + size / 2.0, size / 2.0);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_clear_button_bg)));
        render.draw_shape(Shape::Circle(ShapeAttr(bg_circle, bg_draw_attr)));

        let x_color = theme.input_clear_x_color;
        let line_width = 1.6f32;
        let pad = 4.5f32;
        let x_draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(line_width as u32).color_style(ColorStyle::Color(x_color)));

        let diag1 = Line {
            p1: Point::new((bx + pad) as i32, (by + pad) as i32),
            p2: Point::new((bx + size - pad) as i32, (by + size - pad) as i32),
            width: line_width,
            color: x_color,
        };
        render.draw_shape(Shape::Line(ShapeAttr(diag1, x_draw_attr.clone())));

        let diag2 = Line {
            p1: Point::new((bx + size - pad) as i32, (by + pad) as i32),
            p2: Point::new((bx + pad) as i32, (by + size - pad) as i32),
            width: line_width,
            color: x_color,
        };
        render.draw_shape(Shape::Line(ShapeAttr(diag2, x_draw_attr)));
    }

    /// 获取选中的日期 (year, month, day)
    pub fn get_selected_date(&self) -> Option<(i32, u32, u32)> {
        self.selected_day.map(|d| (self.year, self.month, d))
    }

    /// 获取月份名称
    fn month_name(&self) -> String {
        let names = ["1月", "2月", "3月", "4月", "5月", "6月",
                     "7月", "8月", "9月", "10月", "11月", "12月"];
        names[(self.month - 1) as usize].to_string()
    }

    /// 获取日期网格数据（带缓存，月份不变时复用）
    fn get_grid_data_cached_ref(&self) -> std::cell::Ref<'_, [(i32, u32, u32, bool)]> {
        if self.cached_year.get() != self.year || self.cached_month.get() != self.month || self.cached_grid.borrow().is_empty() {
            *self.cached_grid.borrow_mut() = self.compute_grid_data();
            self.cached_year.set(self.year);
            self.cached_month.set(self.month);
        }
        std::cell::Ref::map(self.cached_grid.borrow(), |v| v.as_slice())
    }

    /// 计算日期网格数据（6行7列=42个单元格）
    fn compute_grid_data(&self) -> Vec<(i32, u32, u32, bool)> {
        let mut grid = Vec::with_capacity(42);

        let first_day = Self::first_day_of_month(self.year, self.month);
        let offset = if first_day >= self.first_day_of_week {
            first_day - self.first_day_of_week
        } else {
            7 - self.first_day_of_week + first_day
        };

        // 上个月的日期
        let (prev_year, prev_month) = if self.month == 1 {
            (self.year - 1, 12u32)
        } else {
            (self.year, self.month - 1)
        };
        let prev_days = Self::days_in_month(prev_year, prev_month);

        for i in 0..offset {
            let day = prev_days - offset + 1 + i;
            grid.push((prev_year, prev_month, day, false));
        }

        // 当月日期
        let days = Self::days_in_month(self.year, self.month);
        for day in 1..=days {
            grid.push((self.year, self.month, day, true));
        }

        // 下个月的日期
        let (next_year, next_month) = if self.month == 12 {
            (self.year + 1, 1u32)
        } else {
            (self.year, self.month + 1)
        };
        let remaining = 42 - grid.len();
        for day in 1..=remaining as u32 {
            grid.push((next_year, next_month, day, false));
        }

        grid
    }

    /// 检测点击位置对应的日期
    pub fn hit_test(&self, mx: f32, my: f32) -> Option<(i32, u32, u32)> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }

        // 检查是否点击了导航按钮
        let header_y = self.y;
        if my >= header_y && my <= header_y + self.header_height {
            let cell_width = self.width / 7.0;
            // 清除按钮（×）优先：位于 prev/next 两带之间的空白区，与两者不重叠
            if self.is_clear_button_clicked(mx, my) {
                return Some((self.year, self.month, HIT_CLEAR));
            }
            // 上一月按钮区域
            if mx >= self.x && mx < self.x + cell_width {
                return Some((self.year, self.month, 0)); // 0 表示上一月
            }
            // 下一月按钮区域
            if mx >= self.x + self.width - cell_width && mx <= self.x + self.width {
                return Some((self.year, self.month, HIT_NEXT_MONTH));
            }
            return None;
        }

        // 检查日期单元格
        let grid_top = self.y + self.header_height + self.weekday_height;
        if my < grid_top {
            return None;
        }

        let cell_width = self.width / 7.0;
        let grid = self.compute_grid_data();

        let col = ((mx - self.x) / cell_width) as usize;
        let row = ((my - grid_top) / self.cell_height()) as usize;

        if row < 6 && col < 7 {
            let idx = row * 7 + col;
            if idx < grid.len() {
                let (y, m, d, is_current) = grid[idx];
                if is_current {
                    return Some((y, m, d));
                }
            }
        }

        None
    }

    /// 处理鼠标点击，返回选中的日期（翻月/清除不算选中，返回 None）
    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<(i32, u32, u32)> {
        let result = self.hit_test(mx, my)?;
        let (_, _, day) = result;

        if day == 0 {
            self.prev_month();
            return None;
        }
        if day == HIT_NEXT_MONTH {
            self.next_month();
            return None;
        }
        if day == HIT_CLEAR {
            // 只清值不翻月；清完记 pending_clear 供上层冒泡空值 @change
            self.clear();
            self.pending_clear = true;
            return None;
        }

        self.selected_day = Some(day);
        Some(result)
    }

    /// 处理鼠标移动，更新悬停状态
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        let grid_top = self.y + self.header_height + self.weekday_height;
        if my < grid_top || mx < self.x || mx > self.x + self.width {
            self.hovered_cell = None;
            return;
        }

        let cell_width = self.width / 7.0;
        let col = ((mx - self.x) / cell_width) as usize;
        let row = ((my - grid_top) / self.cell_height()) as usize;

        if row < 6 && col < 7 {
            self.hovered_cell = Some(row * 7 + col);
        } else {
            self.hovered_cell = None;
        }
    }

    /// 计算日期单元格高度
    fn cell_height(&self) -> f32 {
        let available = self.height - self.header_height - self.weekday_height;
        available / 6.0
    }
}

impl Widget for Calendar {
    fn render(&self, render: &mut dyn Render) {
        let cell_width = self.width / 7.0;
        let cell_h = self.cell_height();

        // 预计算日期文本宽度（仅首次调用时计算）
        if !self.day_widths_computed.get() {
            let mut widths = self.day_text_widths.borrow_mut();
            for day in 1..=31u32 {
                widths[(day - 1) as usize] = render.get_text_width(&day.to_string(), 10.0);
            }
            self.day_widths_computed.set(true);
        }

        // 整体背景
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.cell_bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        // ===== 头部：月份年份 + 导航按钮 =====
        let header_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.header_height as i32);
        let header_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.header_bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(header_rect, header_draw_attr)));

        // 上一月按钮 "<"
        let prev_text = Text::new(
            (self.x + cell_width / 2.0 - 4.0) as i32,
            (self.y + (self.header_height - 11.0) / 2.0) as i32,
            "<".to_string(),
        ).with_font(Font::new("Microsoft YaHei".to_string(), 11.0));
        let prev_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.header_text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(prev_text, prev_draw_attr)));

        // 下一月按钮 ">"
        let next_text = Text::new(
            (self.x + self.width - cell_width / 2.0 - 4.0) as i32,
            (self.y + (self.header_height - 11.0) / 2.0) as i32,
            ">".to_string(),
        ).with_font(Font::new("Microsoft YaHei".to_string(), 11.0));
        let next_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.header_text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(next_text, next_draw_attr)));

        // 月份年份标题
        let title = format!("{} {}", self.year, self.month_name());
        let title_width = render.get_text_width(&title, 11.0);
        let title_text = Text::new(
            (self.x + (self.width - title_width) / 2.0) as i32,
            (self.y + (self.header_height - 11.0) / 2.0) as i32,
            title,
        ).with_font(Font::new("Microsoft YaHei".to_string(), 11.0));
        let title_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.header_text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_draw_attr)));

        // 开启 clearable 且有选中日期时，头部补绘 × 清除按钮
        self.render_clear_button(render);

        // ===== 星期标题行 =====
        let weekday_y = self.y + self.header_height;
        let weekday_rect = Rectangle::new(self.x as i32, weekday_y as i32, self.width as i32, self.weekday_height as i32);
        let weekday_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.weekday_bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(weekday_rect, weekday_draw_attr)));

        for (i, &name) in WEEKDAYS.iter().enumerate() {
            let col = (i as u32 + self.first_day_of_week) % 7;
            let text_x = self.x + col as f32 * cell_width + (cell_width - 10.0) / 2.0;
            let text_y = weekday_y + (self.weekday_height - 10.0) / 2.0;
            let text = Text::new(text_x as i32, text_y as i32, name.to_string())
                .with_font(Font::new("Microsoft YaHei".to_string(), 10.0));
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.weekday_text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }

        // ===== 日期网格（使用缓存） =====
        let grid = self.get_grid_data_cached_ref();
        let grid_top = weekday_y + self.weekday_height;

        for (idx, &(cell_year, cell_month, cell_day, is_current_month)) in grid.iter().enumerate() {
            let row = idx / 7;
            let col = idx % 7;
            let cell_x = self.x + col as f32 * cell_width;
            let cell_y = grid_top + row as f32 * cell_h;

            let is_today = cell_year == self.today_year
                && cell_month == self.today_month
                && cell_day == self.today_day;

            let is_selected = is_current_month
                && cell_year == self.year
                && cell_month == self.month
                && self.selected_day == Some(cell_day);

            let is_hovered = self.hovered_cell == Some(idx);

            let bg_color = if is_selected {
                self.selected_bg_color
            } else if is_today {
                self.today_bg_color
            } else if is_hovered && is_current_month {
                self.cell_hover_bg_color
            } else {
                self.cell_bg_color
            };

            let cell_rect = Rectangle::new(cell_x as i32, cell_y as i32, cell_width as i32, cell_h as i32);
            let cell_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(cell_rect, cell_draw_attr)));

            let text_color = if is_selected {
                self.selected_text_color
            } else if is_today {
                self.today_text_color
            } else if is_current_month {
                self.day_text_color
            } else {
                self.other_month_text_color
            };

            let text_width = if cell_day >= 1 && cell_day <= 31 {
                self.day_text_widths.borrow()[(cell_day - 1) as usize]
            } else {
                0.0
            };
            let text_x = cell_x + (cell_width - text_width) / 2.0;
            let text_y = cell_y + (cell_h - 10.0) / 2.0;

            let day_str = cell_day.to_string();
            let text = Text::new(text_x as i32, text_y as i32, day_str)
                .with_font(Font::new("Microsoft YaHei".to_string(), 10.0));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        }

        // 绘制网格线
        let line_color = Color::rgb(60, 60, 70);
        let line_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(line_color)));

        for row in 0..=6 {
            let line_y = grid_top + row as f32 * cell_h;
            let line = Rectangle::new(self.x as i32, line_y as i32, self.width as i32, 1);
            render.draw_shape(Shape::Rectangle(ShapeAttr(line, line_draw_attr.clone())));
        }

        for col in 0..=7 {
            let line_x = self.x + col as f32 * cell_width;
            let line = Rectangle::new(line_x as i32, grid_top as i32, 1, (cell_h * 6.0) as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(line, line_draw_attr.clone())));
        }

        // 头部分割线
        let header_line = Rectangle::new(self.x as i32, (self.y + self.header_height) as i32, self.width as i32, 1);
        let header_line_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(70, 70, 82))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(header_line, header_line_draw_attr)));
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
        // 本组件未派生 BindableWidget，可绑定字段需在此逐个接手，否则 `{{}}` 绑定与设计器实时编辑会默默失效
        match attr_name {
            "clearable" => {
                self.clearable = crate::ui::attr_parse::parse_bool(value);
                return;
            }
            _ => {}
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

/// **日历控件的清除能力（`clearable`）**：opt-in、头部 × 只在有选中日期时出现，
/// 命中走 `HIT_CLEAR` 哨兵（与翻月的 0/32 同机制），清除后必须经 `take_pending_change`
/// 冒泡一次空值 @change——否则界面清空了而绑定与业务侧毫无察觉。
#[cfg(test)]
mod tests {
    use super::*;

    const CAL_W: f32 = 320.0;
    const CAL_H: f32 = 300.0;
    const HEADER_H: f32 = 28.0;

    /// 头部 × 的中心（与 `clear_rect` 同源：位「下一月」按钮带左侧 4px，边长 16）
    fn clear_center() -> (f32, f32) {
        let cell_width = CAL_W / 7.0;
        let x = CAL_W - cell_width - 4.0 - 16.0;
        (x + 8.0, (HEADER_H - 16.0) / 2.0 + 8.0)
    }

    /// 「下一月」按钮带中心（用于确认 × 不抢占翻月命中）
    fn next_center() -> (f32, f32) {
        let cell_width = CAL_W / 7.0;
        (CAL_W - cell_width / 2.0, HEADER_H / 2.0)
    }

    /// 已选中 2026-09-29 的日历
    fn calendar() -> Calendar {
        let mut c = Calendar::new(0.0, 0.0, CAL_W, CAL_H);
        c.year = 2026;
        c.month = 9;
        c.selected_day = Some(29);
        c
    }

    /// 默认关闭：该点仍只是头部空白区，不产生任何清除副作用。
    #[test]
    fn clearable_off_leaves_header_untouched() {
        let mut c = calendar();
        assert!(!c.clearable, "clearable 应为 opt-in");
        let (mx, my) = clear_center();
        assert!(!c.is_clear_button_clicked(mx, my));
        assert!(c.hit_test(mx, my).is_none(), "未开启清除时该点应仍是头部空白区");
        assert!(c.handle_click(mx, my).is_none());
        assert_eq!(c.selected_day, Some(29), "不应误清");
        assert_eq!(c.take_pending_change(), None);
    }

    /// × 命中走哨兵 33，且不抢占 prev/next 两带的既有命中（0 / 32）。
    #[test]
    fn clear_button_uses_sentinel_and_does_not_steal_month_nav() {
        let mut c = calendar();
        c.clearable = true;
        let (mx, my) = clear_center();
        assert_eq!(c.hit_test(mx, my), Some((2026, 9, HIT_CLEAR)), "× 应命中清除哨兵");
        let (nx, ny) = next_center();
        assert_eq!(c.hit_test(nx, ny), Some((2026, 9, HIT_NEXT_MONTH)), "下一月带不应被抢占");
        assert_eq!(c.hit_test(10.0, 14.0), Some((2026, 9, 0)), "上一月带不应被抢占");
    }

    /// 点 × 后：选中清空、月份不动，并恰好好冒泡一次空值 @change（pending 为一次性）。
    #[test]
    fn clicking_clear_empties_selection_and_bubbles_once() {
        let mut c = calendar();
        c.clearable = true;
        let (mx, my) = clear_center();
        assert!(c.handle_click(mx, my).is_none(), "清除不是选中，不应返回日期元组");
        assert_eq!(c.selected_day, None);
        assert_eq!((c.year, c.month), (2026, 9), "清除不应顺带翻月");
        assert!(c.get_selected_date().is_none());
        assert_eq!(c.take_pending_change(), Some(String::new()), "应冒泡一次空值 @change");
        assert_eq!(c.take_pending_change(), None, "pending 为一次性，不得重复派发");
    }

    /// 无选中值时不给清除入口（避免点空白处误触发一次空 @change）。
    #[test]
    fn no_clear_entry_without_selection() {
        let mut c = calendar();
        c.clearable = true;
        c.selected_day = None;
        let (mx, my) = clear_center();
        assert!(!c.is_clear_button_clicked(mx, my), "无选中值时不应出现清除入口");
        assert!(c.handle_click(mx, my).is_none());
        assert_eq!(c.take_pending_change(), None);
    }

    /// 正常选中不走 pending 通道；程序化 `clear()` 也不补发事件（否则会形同回调重入）。
    #[test]
    fn normal_selection_and_programmatic_clear_are_not_pendings() {
        let mut c = calendar();
        c.clearable = true;
        c.select_day(15);
        assert_eq!(c.get_selected_date(), Some((2026, 9, 15)));
        assert_eq!(c.take_pending_change(), None, "选中不经 pending 通道");
        c.clear();
        assert!(c.selected_day.is_none());
        assert_eq!((c.year, c.month), (2026, 9), "clear() 只清值不翻月");
        assert_eq!(c.take_pending_change(), None, "程序化 clear() 不应补发 @change");
    }

    /// 翻月本就清空选中（既有语义），但不算用户清除，不应误发空值 @change。
    #[test]
    fn month_nav_still_drops_selection_without_clear_pending() {
        let mut c = calendar();
        c.clearable = true;
        let (nx, ny) = next_center();
        assert!(c.handle_click(nx, ny).is_none());
        assert_eq!((c.year, c.month), (2026, 10));
        assert_eq!(c.selected_day, None, "翻月本就清空选中");
        assert_eq!(c.take_pending_change(), None, "翻月不算用户清除");
    }

    /// DSL 静态写法经工厂臂落字段，`{{}}` 绑定与设计器实时编辑走手写的 `Widget::set_attr`。
    #[test]
    fn dsl_clearable_reaches_field_via_factory_and_set_attr() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let src = r#"Calendar { clearable: true width: 320px height: 300px year: 2026 month: 9 selected-day: 29 }"#;
        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Calendar 应创建成功");
        {
            let guard = ptr.lock().unwrap();
            let c = guard.as_any().downcast_ref::<Calendar>().unwrap();
            assert!(c.clearable, "`clearable: true` 应经工厂臂落字段");
            assert_eq!(c.selected_day, Some(29));
        }

        let plain = parse_layout(r#"Calendar { width: 320px height: 300px }"#);
        let plain_layouts = huiyu_gui_ui::tree::locate::locate(&plain);
        let pptr = crate::component::widget::widget_trait::create_widget(&plain[0], &plain_layouts[0], 1.0)
            .expect("Calendar 应创建成功");
        let mut guard = pptr.lock().unwrap();
        assert!(
            !guard.as_any().downcast_ref::<Calendar>().unwrap().clearable,
            "未写 clearable 时应默认关闭"
        );
        guard.set_attr("clearable", "true");
        assert!(guard.as_any().downcast_ref::<Calendar>().unwrap().clearable, "set_attr 应能开启清除能力");
        guard.set_attr("clearable", "false");
        assert!(!guard.as_any().downcast_ref::<Calendar>().unwrap().clearable);
    }
}
