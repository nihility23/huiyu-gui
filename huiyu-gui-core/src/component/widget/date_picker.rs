//! 日期选择器模块
//! 提供弹出式日期选择器：输入框 + 悬浮在最上层的日历面板（Overlay）
//! 点击输入框弹出日历面板，面板内可切换月份并点选日期，选中后自动收起

/// `render_panel` 的参数包，避免长参数列表。
/// `render_month_column` 的参数包，避免长参数列表。
pub struct MonthColumnArgs<'a> {
    pub render: &'a mut dyn Render,
    pub col_x: f32,
    pub panel_y: f32,
    pub col_w: f32,
    pub view_year: i32,
    pub view_month: u32,
    pub selected_day: Option<u32>,
    pub today: (i32, u32, u32),
    pub hovered_cell: Option<usize>,
    pub hover_prev: bool,
    pub hover_next: bool,
    pub range_mode: bool,
    pub anchor_key: Option<i64>,
    pub end_key: Option<i64>,
    pub band: Option<(i64, i64)>,
}

pub struct PanelRenderArgs<'a> {
    pub render: &'a mut dyn Render,
    pub panel_x: f32,
    pub panel_y: f32,
    pub panel_w: f32,
    pub view_year: i32,
    pub view_month: u32,
    pub view2_year: i32,
    pub view2_month: u32,
    pub selected_day: Option<u32>,
    pub today: (i32, u32, u32),
    pub hovered_cell: Option<usize>,
    pub hover_prev: i32,
    pub hover_next: i32,
    pub range_mode: bool,
    pub anchor_key: Option<i64>,
    pub end_key: Option<i64>,
}

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use crate::component::widget::widget_trait::{Clickable, OverlayEntry, Widget};

const WEEKDAYS: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];
const MONTH_NAMES: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];

/// DatePicker 点击处理结果（供 registry / ScrollView 决定 Overlay 注册与事件派发）
pub enum DatePickerClickAction {
    /// 未命中组件，无需处理
    Ignored,
    /// 面板保持展开（面板内交互：切换月份 / 更新 hover），entry 为 Some 时需重注册 Overlay
    KeepExpanded(Option<OverlayEntry>),
    /// 面板刚展开，需注册 Overlay（entry 为 Some）
    Open(Option<OverlayEntry>),
    /// 面板已收起，需注销 Overlay 并标记脏（entry 为 Some 表示本次选中了日期）
    Close(Option<OverlayEntry>),
    /// 已点击 × 清除按钮：选中值被清空，面板本就是收起态故无需动 Overlay，
    /// 但必须重绘输入框并派发空值 @change（不能沿用 Close 的「有值才派发」口径，
    /// 否则清除后 get_selected_date() 返回 None，调用方什么都不会发）。
    Clear,
}

/// 日期选择器组件
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct DatePicker {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 选中的年份
    #[bind(skip)]
    pub year: i32,
    /// 选中的月份 (1-12)
    #[bind(skip)]
    pub month: u32,
    /// 选中的日期
    #[bind(skip)]
    pub selected_day: Option<u32>,
    /// 是否为范围（开始/结束）选择模式（DSL `range: true` 开启）
    pub range: bool,
    /// 是否允许清除已选日期（DSL `clearable: true` 开启，默认关闭）
    pub clearable: bool,
    /// 范围选择的开始日期 (年, 月, 日)
    pub range_start: Option<(i32, u32, u32)>,
    /// 范围选择的结束日期 (年, 月, 日)
    pub range_end: Option<(i32, u32, u32)>,
    /// 日历面板当前浏览的年份（切月只改浏览位置，不清除已选日期）
    #[bind(skip)]
    pub view_year: i32,
    /// 日历面板当前浏览的月份 (1-12)（左日历 / 单选月）
    #[bind(skip)]
    pub view_month: u32,
    /// 范围模式右侧日历浏览的年/月
    #[bind(skip)]
    pub view2_year: i32,
    #[bind(skip)]
    pub view2_month: u32,
    /// 今天的年月日
    #[bind(skip)]
    pub today_year: i32,
    #[bind(skip)]
    pub today_month: u32,
    #[bind(skip)]
    pub today_day: u32,
    /// 是否展开日历面板
    #[bind(skip)]
    pub is_expanded: bool,
    /// 输入框文本
    #[bind(skip)]
    pub display_text: String,
    /// 占位文本（未选择日期时显示）
    pub placeholder: String,
    /// 鼠标悬停状态
    #[bind(skip)]
    pub is_hovered: bool,
    /// 日历面板中悬停的日期单元格（面板编码：`panel*CELLS_PER_PANEL + cell`，-1 表示无）
    #[bind(skip)]
    hovered_cell: i32,
    /// 悬停的月份切换按钮（0=无，1=左/单面板，2=右面板）
    #[bind(skip)]
    hover_prev_month: i32,
    #[bind(skip)]
    hover_next_month: i32,
    /// 所在 ScrollView 的滚动偏移（由 ScrollView 在点击时写入）。Overlay 以屏幕坐标
    /// 渲染/命中，面板 y 需减去该偏移；顶层 DatePicker 该值为 0。
    #[bind(skip)]
    pub scroll_offset: f32,
    /// 与 overlay render_fn 共享的面板悬停状态（面板重绘不依赖重注册）
    hovered_cell_shared: Arc<AtomicI32>,
    hover_prev_shared: Arc<AtomicI32>,
    hover_next_shared: Arc<AtomicI32>,
    /// 边框圆角
    pub border_radius: f32,
    /// 右侧图标图片路径（DSL `icon: "assets/image/date.png"`）：非空即用图片替换内置 emoji 日历图标。
    /// 与清理按钮（×）共用右侧同一个槽位，× 出现时仍以 × 优先（与 emoji 时代口径一致）。
    pub icon: String,
    /// 右侧图标边长（DSL `icon-size: 14px`，默认 14）：贴着输入框右缘内缩 24px 起画、垂直居中。
    pub icon_size: f32,
}

impl DatePicker {
    /// 日历面板高度
    const PANEL_H: f32 = 240.0;
    /// 面板头部（年月 + 月份切换按钮）高度
    const HEADER_H: f32 = 28.0;
    /// 星期标题行高度
    const WEEKDAY_H: f32 = 22.0;
    /// 输入框与面板的间距
    const GAP: f32 = 4.0;
    /// 范围双日历：每面板 6 行 × 7 列 = 42 个单元格，用于编码 hover 所属面板
    const CELLS_PER_PANEL: i32 = 42;
    /// 清除按钮（×）边长与右侧内缩，与 Input 的 clearable 完全同参
    const CLEAR_SIZE: f32 = 16.0;
    const CLEAR_INSET: f32 = 8.0;

    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let (ty, tm, td) = Self::today();
        Self {
            x, y, width, height,
            year: ty,
            month: tm,
            selected_day: None,
            range: false,
            clearable: false,
            range_start: None,
            range_end: None,
            view_year: ty,
            view_month: tm,
            view2_year: if tm == 12 { ty + 1 } else { ty },
            view2_month: if tm == 12 { 1 } else { tm + 1 },
            today_year: ty,
            today_month: tm,
            today_day: td,
            is_expanded: false,
            display_text: String::new(),
            placeholder: String::new(),
            is_hovered: false,
            hovered_cell: -1,
            hover_prev_month: 0,
            hover_next_month: 0,
            scroll_offset: 0.0,
            hovered_cell_shared: Arc::new(AtomicI32::new(-1)),
            hover_prev_shared: Arc::new(AtomicI32::new(0)),
            hover_next_shared: Arc::new(AtomicI32::new(0)),
            border_radius: 4.0,
            icon: String::new(),
            icon_size: 14.0,
        }
    }

    fn today() -> (i32, u32, u32) {
        let now = crate::common::time_compat::SystemTime::now();
        let duration = now.duration_since(crate::common::time_compat::UNIX_EPOCH).unwrap_or_default();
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

    /// 把 (年,月,日) 映射为可比较的整数键（年正数、月/日零填充，字典序即时间序）
    fn date_key(y: i32, m: u32, d: u32) -> i64 {
        (y as i64) * 10000 + (m as i64) * 100 + d as i64
    }

    /// 给定面板单元格索引，返回其若属于当前浏览月的日（否则 None）
    fn cell_day_of_view(view_year: i32, view_month: u32, cell_index: usize) -> Option<u32> {
        let first_day = Self::first_day_of_month(view_year, view_month) as usize;
        let dim = Self::days_in_month(view_year, view_month) as usize;
        if cell_index < first_day || cell_index >= first_day + dim {
            None
        } else {
            Some((cell_index - first_day + 1) as u32)
        }
    }

    /// 获取选中的日期字符串（范围模式下为 `开始 ~ 结束`）
    pub fn get_selected_date(&self) -> Option<String> {
        if self.range {
            match (self.range_start, self.range_end) {
                (Some(s), Some(e)) => Some(format!(
                    "{}-{:02}-{:02} ~ {}-{:02}-{:02}", s.0, s.1, s.2, e.0, e.1, e.2)),
                _ => None,
            }
        } else {
            self.selected_day.map(|d| format!("{}-{:02}-{:02}", self.year, self.month, d))
        }
    }

    /// 是否已有可清除的选中值。范围模式只要起止任一端存在即算有值，
    /// 否则「只点了开始日期」这种半成品状态会没有清除入口、又只能展开面板才能重置。
    pub fn has_value(&self) -> bool {
        if self.range {
            self.range_start.is_some() || self.range_end.is_some()
        } else {
            self.selected_day.is_some()
        }
    }

    /// 清空选中值（范围模式连同起止一并清空）。
    /// 只清值、不动 `view_*` 浏览年月：清除后重新展开仍停在上次浏览的月份。
    pub fn clear(&mut self) {
        self.selected_day = None;
        self.range_start = None;
        self.range_end = None;
        self.display_text = String::new();
    }

    /// 清除按钮几何 (x, y, size)；`clearable` 未开启、无值或面板展开时返回 None。
    /// 绘制与命中判定共用此一处，保证 × 出现在哪就能点哪；
    /// 面板展开时不给清除入口，是为了让输入框区域的点击专心用于收起面板。
    fn clear_rect(&self) -> Option<(f32, f32, f32)> {
        if !self.clearable || self.is_expanded || !self.has_value() {
            return None;
        }
        let x = self.x + self.width - Self::CLEAR_SIZE - Self::CLEAR_INSET;
        let y = self.y + (self.height - Self::CLEAR_SIZE) / 2.0;
        Some((x, y, Self::CLEAR_SIZE))
    }

    /// × 是否应绘制：在 `clear_rect` 基础上再要求鼠标悬停（与 Input 的 clearable 观感一致，
    /// 常态仍显示 📅 日历图标）。
    fn clear_button_shown(&self) -> bool {
        self.clear_rect().is_some() && self.is_hovered
    }

    /// 点击是否落在清除按钮上。**不**检查 `is_hovered`，与 Input 同口径，
    /// 否则触屏设备（不会产生 mouse_move）将完全没有清除能力。
    pub fn is_clear_button_clicked(&self, mx: f32, my: f32) -> bool {
        match self.clear_rect() {
            Some((x, y, size)) => mx >= x && mx <= x + size && my >= y && my <= y + size,
            None => false,
        }
    }

    /// 绘制 ×：圆形底 + 两条对角线，复用 theme.input_clear_button_bg / input_clear_x_color
    /// 两个色位，与 Input 的清除按钮同一套视觉，不另立配色口径。
    fn render_clear_button(&self, render: &mut dyn Render) {
        let (bx, by, size) = match self.clear_rect() {
            Some(r) => r,
            None => return,
        };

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

    /// 单个月历列宽（与输入框等宽，最小 240）
    fn month_col_w(&self) -> f32 {
        self.width.max(240.0)
    }

    /// 面板总宽：范围模式为两列并排，单选取一列
    fn total_panel_w(&self) -> f32 {
        if self.range { self.month_col_w() * 2.0 } else { self.month_col_w() }
    }

    /// 下一个月 (年,月)
    fn next_month(y: i32, m: u32) -> (i32, u32) {
        if m == 12 { (y + 1, 1) } else { (y, m + 1) }
    }

    /// 上一个月 (年,月)
    fn prev_month(y: i32, m: u32) -> (i32, u32) {
        if m == 1 { (y - 1, 12) } else { (y, m - 1) }
    }

    /// 把面板日期单元格索引换算为当月日期（非当月单元格返回 None）
    fn cell_to_day(&self, cell_index: usize) -> Option<u32> {
        Self::cell_day_of_view(self.view_year, self.view_month, cell_index)
    }

    /// 同步共享 hover 原子（供 overlay render_fn 读取）
    fn sync_hover_shared(&self) {
        self.hovered_cell_shared.store(self.hovered_cell, Ordering::Relaxed);
        self.hover_prev_shared.store(self.hover_prev_month, Ordering::Relaxed);
        self.hover_next_shared.store(self.hover_next_month, Ordering::Relaxed);
    }

    /// 处理点击，返回 Overlay 动作与状态变化。
    ///
    /// 注意：`mx/my` 为内容空间坐标（与组件 x/y 同坐标系）；
    /// Overlay 命中路径传入的是屏幕坐标，调用方需先加回 scroll_offset。
    /// `source_id` 为组件在 registry 中的 id（展开时用于创建 Overlay 条目）。
    pub fn handle_click(&mut self, mx: f32, my: f32, source_id: u64) -> DatePickerClickAction {
        // 点击输入框区域：切换展开
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height {
            // 清除优先于展开切换：命中 × 只清值，不应顺带把面板展开出去
            if self.is_clear_button_clicked(mx, my) {
                self.clear();
                return DatePickerClickAction::Clear;
            }
            if self.is_expanded {
                self.is_expanded = false;
                return DatePickerClickAction::Close(None);
            }
            self.is_expanded = true;
            if self.range {
                // 左日历定位到开始月，右日历为开始的下月
                if let Some((sy, sm, _)) = self.range_start {
                    self.view_year = sy;
                    self.view_month = sm;
                    let (y2, m2) = Self::next_month(sy, sm);
                    self.view2_year = y2;
                    self.view2_month = m2;
                } else {
                    let (y2, m2) = Self::next_month(self.view_year, self.view_month);
                    self.view2_year = y2;
                    self.view2_month = m2;
                }
            } else if self.selected_day.is_some() {
                self.view_year = self.year;
                self.view_month = self.month;
            }
            self.hovered_cell = -1;
            self.sync_hover_shared();
            return DatePickerClickAction::Open(Some(self.create_overlay_entry(source_id)));
        }

        if !self.is_expanded {
            return DatePickerClickAction::Ignored;
        }

        let mw = self.month_col_w();
        let total_w = self.total_panel_w();
        let panel_x = self.x;
        let panel_y = self.y + self.height + Self::GAP;

        // 点击面板外：收起
        if mx < panel_x || mx > panel_x + total_w || my < panel_y || my > panel_y + Self::PANEL_H {
            self.is_expanded = false;
            return DatePickerClickAction::Close(None);
        }

        let btn_size = 20.0;
        let btn_y = panel_y + (Self::HEADER_H - btn_size) / 2.0;
        let cell_start_y = panel_y + Self::HEADER_H + Self::WEEKDAY_H;
        let cell_h = (Self::PANEL_H - Self::HEADER_H - Self::WEEKDAY_H) / 6.0;

        if self.range {
            // 判定点击位于左列还是右列
            let (col_base, is_right) = if mx < panel_x + mw {
                (panel_x, false)
            } else {
                (panel_x + mw, true)
            };
            let (vy, vm) = if is_right { (self.view2_year, self.view2_month) } else { (self.view_year, self.view_month) };

            // 本列翻月按钮
            if my >= btn_y && my <= btn_y + btn_size {
                let prev_x = col_base + 8.0;
                let next_x = col_base + mw - btn_size - 8.0;
                if mx >= prev_x && mx <= prev_x + btn_size {
                    let (y, m) = Self::prev_month(vy, vm);
                    if is_right { self.view2_year = y; self.view2_month = m; }
                    else { self.view_year = y; self.view_month = m; }
                    self.sync_hover_shared();
                    return DatePickerClickAction::KeepExpanded(Some(self.create_overlay_entry(source_id)));
                }
                if mx >= next_x && mx <= next_x + btn_size {
                    let (y, m) = Self::next_month(vy, vm);
                    if is_right { self.view2_year = y; self.view2_month = m; }
                    else { self.view_year = y; self.view_month = m; }
                    self.sync_hover_shared();
                    return DatePickerClickAction::KeepExpanded(Some(self.create_overlay_entry(source_id)));
                }
            }

            // 单元格点击 → 起止选择
            let cell_w = mw / 7.0;
            if my >= cell_start_y && my <= panel_y + Self::PANEL_H {
                let row = ((my - cell_start_y) / cell_h) as usize;
                let col = ((mx - col_base) / cell_w).max(0.0) as usize;
                if row < 6 && col < 7
                    && let Some(d) = Self::cell_day_of_view(vy, vm, row * 7 + col) {
                        let clicked = (vy, vm, d);
                        let clicked_key = Self::date_key(vy, vm, d);
                        match (self.range_start, self.range_end) {
                            (Some(s), None) if clicked_key >= Self::date_key(s.0, s.1, s.2) => {
                                // 第二次点击且不早于开始 → 确定结束，收起面板并派发 @change
                                self.range_end = Some(clicked);
                                self.display_text = format!(
                                    "{}-{:02}-{:02} ~ {}-{:02}-{:02}",
                                    s.0, s.1, s.2, clicked.0, clicked.1, clicked.2);
                                self.is_expanded = false;
                                return DatePickerClickAction::Close(None);
                            }
                            _ => {
                                // 首次点击（或点了更早日期）→ 定为新开始，左列复位到开始月、右列为其下月
                                self.range_start = Some(clicked);
                                self.range_end = None;
                                self.year = vy;
                                self.month = vm;
                                self.selected_day = Some(d);
                                self.display_text = String::new();
                                self.view_year = vy;
                                self.view_month = vm;
                                let (y2, m2) = Self::next_month(vy, vm);
                                self.view2_year = y2;
                                self.view2_month = m2;
                                self.hovered_cell = -1;
                                self.sync_hover_shared();
                                return DatePickerClickAction::KeepExpanded(Some(self.create_overlay_entry(source_id)));
                            }
                        }
                    }
            }
            return DatePickerClickAction::KeepExpanded(None);
        }

        // ===== 单选模式 =====
        if my >= btn_y && my <= btn_y + btn_size {
            if mx >= panel_x + 8.0 && mx <= panel_x + 8.0 + btn_size {
                let (y, m) = Self::prev_month(self.view_year, self.view_month);
                self.view_year = y;
                self.view_month = m;
                self.sync_hover_shared();
                return DatePickerClickAction::KeepExpanded(Some(self.create_overlay_entry(source_id)));
            }
            if mx >= panel_x + total_w - btn_size - 8.0 && mx <= panel_x + total_w - 8.0 {
                let (y, m) = Self::next_month(self.view_year, self.view_month);
                self.view_year = y;
                self.view_month = m;
                self.sync_hover_shared();
                return DatePickerClickAction::KeepExpanded(Some(self.create_overlay_entry(source_id)));
            }
        }

        let cell_w = total_w / 7.0;
        if my >= cell_start_y && mx >= panel_x && mx <= panel_x + total_w {
            let row = ((my - cell_start_y) / cell_h) as usize;
            let col = ((mx - panel_x) / cell_w) as usize;
            if row < 6 && col < 7 {
                if let Some(d) = self.cell_to_day(row * 7 + col) {
                    self.year = self.view_year;
                    self.month = self.view_month;
                    self.selected_day = Some(d);
                    self.display_text = format!("{}-{:02}-{:02}", self.year, self.month, d);
                    self.is_expanded = false;
                    return DatePickerClickAction::Close(None);
                }
                return DatePickerClickAction::KeepExpanded(None);
            }
        }

        DatePickerClickAction::KeepExpanded(None)
    }

    /// 处理鼠标移动（`mx/my` 为屏幕坐标），返回 (输入框/单元格状态变化, 面板 hover 变化)
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) -> (bool, bool) {
        let screen_y = self.y - self.scroll_offset;
        let was_hovered = self.is_hovered;
        self.is_hovered = mx >= self.x && mx <= self.x + self.width
            && my >= screen_y && my <= screen_y + self.height;

        let old_prev = self.hover_prev_month;
        let old_next = self.hover_next_month;
        self.hover_prev_month = 0;
        self.hover_next_month = 0;
        if !self.is_expanded {
            let cell_changed = self.hovered_cell != -1;
            if cell_changed {
                self.hovered_cell = -1;
            }
            self.sync_hover_shared();
            return (was_hovered != self.is_hovered || cell_changed, false);
        }

        let mw = self.month_col_w();
        let panel_x = self.x;
        let panel_y = screen_y + self.height + Self::GAP;
        // 范围模式为左右两列，单选模式仅左列
        let cols = if self.range { 2usize } else { 1usize };

        let btn_size = 20.0;
        let btn_y = panel_y + (Self::HEADER_H - btn_size) / 2.0;
        let cell_start_y = panel_y + Self::HEADER_H + Self::WEEKDAY_H;
        let cell_h = (Self::PANEL_H - Self::HEADER_H - Self::WEEKDAY_H) / 6.0;
        let cell_w = mw / 7.0;

        let old_hovered = self.hovered_cell;
        self.hovered_cell = -1;

        for panel in 0..cols {
            let col_base = panel_x + (panel as f32) * mw;
            if mx < col_base || mx > col_base + mw {
                continue;
            }
            // 本列翻月按钮 hover
            if my >= btn_y && my <= btn_y + btn_size {
                let prev_x = col_base + 8.0;
                let next_x = col_base + mw - btn_size - 8.0;
                if mx >= prev_x && mx <= prev_x + btn_size {
                    self.hover_prev_month = panel as i32 + 1;
                }
                if mx >= next_x && mx <= next_x + btn_size {
                    self.hover_next_month = panel as i32 + 1;
                }
            }
            // 日期单元格 hover（面板编码）
            if my >= cell_start_y && my <= panel_y + Self::PANEL_H {
                let row = ((my - cell_start_y) / cell_h) as usize;
                let col = ((mx - col_base) / cell_w).max(0.0) as usize;
                if row < 6 && col < 7 {
                    self.hovered_cell = panel as i32 * Self::CELLS_PER_PANEL + (row * 7 + col) as i32;
                }
            }
        }

        let panel_changed = old_hovered != self.hovered_cell
            || old_prev != self.hover_prev_month
            || old_next != self.hover_next_month;
        self.sync_hover_shared();
        (was_hovered != self.is_hovered, panel_changed)
    }

    /// 创建日历面板 Overlay 条目（展开时调用），source_id 为组件在 registry 中的 id
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let screen_y = self.y - self.scroll_offset;
        let panel_w = self.total_panel_w();
        let panel_x = self.x;
        let panel_y = screen_y + self.height + Self::GAP;

        // bounds 覆盖输入框与面板，保证两者区域内的点击都由 Overlay 接管
        let bounds = (panel_x, screen_y, panel_w, self.height + Self::GAP + Self::PANEL_H);

        // 渲染所需状态快照（hover 通过共享原子动态读取，无需重注册）
        let view_year = self.view_year;
        let view_month = self.view_month;
        let view2_year = self.view2_year;
        let view2_month = self.view2_month;
        let selected = if self.view_year == self.year && self.view_month == self.month {
            self.selected_day
        } else {
            None
        };
        let (ty, tm, td) = (self.today_year, self.today_month, self.today_day);
        // 范围模式快照：开始/结束的绝对日期键（跨月比较）；range_mode 决定是否绘双日历与高亮
        let range_mode = self.range;
        let anchor_key = self.range_start.map(|s| Self::date_key(s.0, s.1, s.2));
        let end_key = self.range_end.map(|e| Self::date_key(e.0, e.1, e.2));
        let hovered_cell_shared = Arc::clone(&self.hovered_cell_shared);
        let hover_prev_shared = Arc::clone(&self.hover_prev_shared);
        let hover_next_shared = Arc::clone(&self.hover_next_shared);

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                let hovered_cell = {
                    let v = hovered_cell_shared.load(Ordering::Relaxed);
                    if v >= 0 { Some(v as usize) } else { None }
                };
                let hover_prev = hover_prev_shared.load(Ordering::Relaxed);
                let hover_next = hover_next_shared.load(Ordering::Relaxed);
                DatePicker::render_panel(PanelRenderArgs { render, panel_x, panel_y, panel_w, view_year, view_month, view2_year, view2_month, selected_day: selected, today: (ty, tm, td), hovered_cell, hover_prev, hover_next, range_mode, anchor_key, end_key });
            });

        let (ix, iw, ih) = (self.x, self.width, self.height);
        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                // 输入框区域或面板区域
                let in_input = mx >= ix && mx <= ix + iw && my >= screen_y && my <= screen_y + ih;
                let in_panel = mx >= panel_x && mx <= panel_x + panel_w
                    && my >= panel_y && my <= panel_y + Self::PANEL_H;
                in_input || in_panel
            });

        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }

    /// 渲染日历面板（Overlay 层，坐标为屏幕坐标）。范围模式为左右两月历并排。
    fn render_panel(args: PanelRenderArgs<'_>) {
    let PanelRenderArgs { render, panel_x, panel_y, panel_w, view_year, view_month, view2_year, view2_month, selected_day, today, hovered_cell, hover_prev, hover_next, range_mode, anchor_key, end_key } = args;
        let theme = crate::theme::get_theme();

        // 面板背景（范围模式为两列总宽）
        let panel_rect = Rectangle::new_with_radius(
            panel_x as i32, panel_y as i32, panel_w as i32, Self::PANEL_H as i32,
            Radius::new_with_same(Unit::Px(6)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(panel_rect,
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_dropdown_bg)))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));

        let col_w = if range_mode { panel_w / 2.0 } else { panel_w };

        // 解码面板编码 hover 到所属列/列内单元格
        let decoded = hovered_cell.map(|c| (c / Self::CELLS_PER_PANEL as usize, c % Self::CELLS_PER_PANEL as usize));
        let h_panel = decoded.map(|d| d.0);
        let h_cell = decoded.map(|d| d.1);

        // 范围预览区间：已定 [start,end] 用之；仅选开始未结束时按 hover 预览
        let hovered_key = if range_mode && end_key.is_none() {
            match (h_panel, h_cell) {
                (Some(p), Some(cell)) => {
                    let (vy, vm) = if p == 1 { (view2_year, view2_month) } else { (view_year, view_month) };
                    Self::cell_day_of_view(vy, vm, cell).map(|d| Self::date_key(vy, vm, d))
                }
                _ => None,
            }
        } else {
            None
        };
        let band: Option<(i64, i64)> = if range_mode {
            match (anchor_key, end_key.or(hovered_key)) {
                (Some(a), Some(b)) => Some((a.min(b), a.max(b))),
                _ => None,
            }
        } else {
            None
        };

        // 左列（单选面板 / 范围模式的开始列）
        let left_local_hover = if h_panel == Some(0) { h_cell } else { None };
        Self::render_month_column(MonthColumnArgs { render, col_x: panel_x, panel_y, col_w, view_year, view_month, selected_day: if range_mode { None } else { selected_day }, today, hovered_cell: left_local_hover, hover_prev: hover_prev == 1, hover_next: hover_next == 1, range_mode, anchor_key, end_key, band });

        // 右列（仅范围模式）
        if range_mode {
            let right_local_hover = if h_panel == Some(1) { h_cell } else { None };
            Self::render_month_column(MonthColumnArgs { render, col_x: panel_x + col_w, panel_y, col_w, view_year: view2_year, view_month: view2_month, selected_day: None, today, hovered_cell: right_local_hover, hover_prev: hover_prev == 2, hover_next: hover_next == 2, range_mode, anchor_key, end_key, band });
        }
    }

    /// 渲染单个月历列（头部 + 星期 + 日期单元格，含范围高亮）
    fn render_month_column(args: MonthColumnArgs<'_>) {
    let MonthColumnArgs { render, col_x, panel_y, col_w, view_year, view_month, selected_day, today, hovered_cell, hover_prev, hover_next, range_mode, anchor_key, end_key, band } = args;
        let theme = crate::theme::get_theme();

        // 头部：年月
        let header_text = format!("{}年{}", view_year, MONTH_NAMES[view_month as usize - 1]);
        let header_font_size = 13.0;
        let header_text_width = render.get_text_width(&header_text, header_font_size);
        let header_text_x = col_x + (col_w - header_text_width) / 2.0;
        let header_text_y = panel_y + (Self::HEADER_H - header_font_size) / 2.0;
        let header_shape = Text::new(header_text_x as i32, header_text_y as i32, header_text)
            .with_font(Font::new(theme.font_family.clone(), header_font_size));
        render.draw_shape(Shape::Text(ShapeAttr(header_shape,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));

        // 月份切换按钮
        let btn_size = 20.0;
        let btn_y = panel_y + (Self::HEADER_H - btn_size) / 2.0;
        let btn_bg = if hover_prev { theme.select_option_bg_hover } else { theme.surface_color };
        let prev_rect = Rectangle::new_with_radius(
            (col_x + 8.0) as i32, btn_y as i32, btn_size as i32, btn_size as i32,
            Radius::new_with_same(Unit::Px(3)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(prev_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(btn_bg))))));
        let prev_text = Text::new((col_x + 14.0) as i32, (btn_y + (btn_size - 12.0) / 2.0) as i32, "<".to_string())
            .with_font(Font::new(theme.font_family.clone(), 12.0));
        render.draw_shape(Shape::Text(ShapeAttr(prev_text,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_arrow_color))))));

        let btn_bg = if hover_next { theme.select_option_bg_hover } else { theme.surface_color };
        let next_rect = Rectangle::new_with_radius(
            (col_x + col_w - btn_size - 8.0) as i32, btn_y as i32, btn_size as i32, btn_size as i32,
            Radius::new_with_same(Unit::Px(3)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(next_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(btn_bg))))));
        let next_text = Text::new((col_x + col_w - btn_size - 2.0) as i32, (btn_y + (btn_size - 12.0) / 2.0) as i32, ">".to_string())
            .with_font(Font::new(theme.font_family.clone(), 12.0));
        render.draw_shape(Shape::Text(ShapeAttr(next_text,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_arrow_color))))));

        // 星期标题
        let cell_w = col_w / 7.0;
        let weekday_font_size = 10.0;
        let weekday_y = panel_y + Self::HEADER_H + (Self::WEEKDAY_H - weekday_font_size) / 2.0;
        for (i, &day_name) in WEEKDAYS.iter().enumerate() {
            let day_x = col_x + (i as f32) * cell_w + (cell_w - weekday_font_size * 0.6) / 2.0;
            let day_text = Text::new(day_x as i32, weekday_y as i32, day_name.to_string())
                .with_font(Font::new(theme.font_family.clone(), weekday_font_size));
            render.draw_shape(Shape::Text(ShapeAttr(day_text,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_placeholder_color))))));
        }

        // 日期单元格
        let cell_start_y = panel_y + Self::HEADER_H + Self::WEEKDAY_H;
        let cell_h = (Self::PANEL_H - Self::HEADER_H - Self::WEEKDAY_H) / 6.0;
        let day_font_size = 11.0;
        let first_day = Self::first_day_of_month(view_year, view_month) as usize;
        let days_in_month = Self::days_in_month(view_year, view_month);
        let prev_month_days = Self::days_in_month(
            if view_month == 1 { view_year - 1 } else { view_year },
            if view_month == 1 { 12 } else { view_month - 1 }
        );

        for row in 0..6 {
            for col in 0..7 {
                let cell_index = row * 7 + col;
                let cell_x = col_x + (col as f32) * cell_w;
                let cell_y_pos = cell_start_y + (row as f32) * cell_h;

                // 计算日期（是否属于当月）
                let (day, is_current_month) = if cell_index < first_day {
                    (prev_month_days - first_day as u32 + cell_index as u32 + 1, false)
                } else if cell_index >= first_day + days_in_month as usize {
                    ((cell_index - first_day - days_in_month as usize) as u32 + 1, false)
                } else {
                    ((cell_index - first_day + 1) as u32, true)
                };

                let is_today = is_current_month
                    && day == today.2 && view_month == today.1 && view_year == today.0;
                let is_selected = !range_mode && is_current_month && Some(day) == selected_day;
                let is_hovered = hovered_cell == Some(cell_index);

                // 范围模式：当前月单元格的日期键与区间/端点判定
                let cell_key = Self::date_key(view_year, view_month, day);
                let is_range_endpoint = range_mode && is_current_month
                    && (Some(cell_key) == anchor_key || Some(cell_key) == end_key);
                let in_band = range_mode && is_current_month && !is_range_endpoint
                    && band.is_some_and(|(lo, hi)| cell_key >= lo && cell_key <= hi);

                // 单元格背景
                if is_selected || is_range_endpoint {
                    // 实心主色（单选选中 / 范围的起止端点）
                    let sel_rect = Rectangle::new(cell_x as i32, cell_y_pos as i32, cell_w as i32, cell_h as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(sel_rect,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color))))));
                } else if in_band {
                    // 区间内浅主色带
                    let band_rect = Rectangle::new(cell_x as i32, cell_y_pos as i32, cell_w as i32, cell_h as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(band_rect,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(
                            theme.primary_color.red, theme.primary_color.green, theme.primary_color.blue, 45)))))));
                } else if is_today {
                    let today_rect = Rectangle::new(cell_x as i32, cell_y_pos as i32, cell_w as i32, cell_h as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(today_rect,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(
                            theme.primary_color.red, theme.primary_color.green, theme.primary_color.blue, 90)))))));
                } else if is_hovered && is_current_month {
                    let hover_rect = Rectangle::new(cell_x as i32, cell_y_pos as i32, cell_w as i32, cell_h as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(hover_rect,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover))))));
                }

                // 日期文字
                let text_color = if is_selected || is_range_endpoint || is_today {
                    theme.on_primary_color
                } else if is_current_month {
                    theme.select_option_text_color
                } else {
                    theme.input_placeholder_color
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

impl Clickable for DatePicker {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

/// DatePicker 的运行期态快照载荷。
///
/// 选中值是整族**最干净**的一个硬缺口：`year/month/selected_day/display_text` 全为
/// `#[bind(skip)]`，`range_start/range_end` 是元组类型（绑定宏不认），而工厂只按字面读
/// 静态 `year/month/day` ⇒ 选中值**连一个 `{{}}` 通道都不存在**，不搬则选完日期后任何
/// 整树重建都会清空输入框并把浏览月弹回今天。
pub struct DatePickerRuntimeState {
    /// 选中的年月日（`selected_day` 为 `None` 表示未选）
    pub year: i32,
    pub month: u32,
    pub selected_day: Option<u32>,
    /// 单选/范围两端（范围模式的真源）
    pub range_start: Option<(i32, u32, u32)>,
    pub range_end: Option<(i32, u32, u32)>,
    /// 面板浏览位置（左/单面板与右面板）
    pub view_year: i32,
    pub view_month: u32,
    pub view2_year: i32,
    pub view2_month: u32,
    /// 输入框展示文本
    pub display_text: String,
}

impl Widget for DatePicker {
    fn runtime_state_snapshot(
        &self,
        _bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        // 未选任何日期 = DSL 初值（今天），无需搬运。
        if self.selected_day.is_none() && self.range_start.is_none() && self.range_end.is_none()
            && self.display_text.is_empty()
        {
            return None;
        }
        Some(Box::new(DatePickerRuntimeState {
            year: self.year,
            month: self.month,
            selected_day: self.selected_day,
            range_start: self.range_start,
            range_end: self.range_end,
            view_year: self.view_year,
            view_month: self.view_month,
            view2_year: self.view2_year,
            view2_month: self.view2_month,
            display_text: self.display_text.clone(),
        }))
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        let Ok(st) = state.downcast::<DatePickerRuntimeState>() else { return };
        self.year = st.year;
        self.month = st.month;
        self.selected_day = st.selected_day;
        self.range_start = st.range_start;
        self.range_end = st.range_end;
        self.view_year = st.view_year;
        self.view_month = st.view_month;
        self.view2_year = st.view2_year;
        self.view2_month = st.view2_month;
        self.display_text = st.display_text;
        // `is_expanded` **故意不回注**：面板是 Overlay，旧面板矩形/单元格编码已随旧实例销毁，
        // 只把展开标志置上会画出一个“看得见但点不动”的面板。重建后让用户重新点开。
    }
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 输入框（日历面板由 Overlay 层绘制，保证悬浮于兄弟节点之上）
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);
        let half_bw = 1.0;
        let (path_x, path_y, path_w, path_h, path_r) = if radius > 0.0 {
            (self.x + half_bw, self.y + half_bw, self.width - half_bw * 2.0, self.height - half_bw * 2.0, (radius - half_bw).max(0.0))
        } else {
            (self.x, self.y, self.width, self.height, 0.0)
        };

        let border_color = if self.is_expanded {
            theme.input_border_focused
        } else if self.is_hovered {
            theme.input_border_hover
        } else {
            theme.input_border_normal
        };

        if radius > 0.0 {
            let rounded_rect = Rectangle::new_with_radius(path_x as i32, path_y as i32, path_w as i32, path_h as i32, Radius::new_with_same(Unit::Px(path_r as i32)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rounded_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_bg_normal)))
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border_color))))));
        } else {
            let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_bg_normal)))
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border_color))))));
        }

        // 输入框文本（未选择时显示占位符）
        let text = if !self.display_text.is_empty() {
            self.display_text.clone()
        } else if !self.placeholder.is_empty() {
            self.placeholder.clone()
        } else {
            if self.range { "选择日期范围".to_string() } else { "请选择日期".to_string() }
        };
        let font_size = 12.0;
        let text_color = if self.display_text.is_empty() { theme.input_placeholder_color } else { theme.input_fg_color };
        let text_x = self.x + 8.0;
        let text_y = self.y + (self.height - font_size) / 2.0;
        let text_shape = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        render.draw_shape(Shape::Text(ShapeAttr(text_shape,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));

        // 输入框右侧图标：开启清除且有值且悬停时以 × 取代 📅（二者同位，不并存）
        if self.clear_button_shown() {
            self.render_clear_button(render);
            return;
        }

        // 日历图标：`icon` 给了图片路径就画图片（与 List 行图标同一条「非预乘 + 后端缩放」
        // 路径），未给则退回下面的 emoji 字体图标——零配置场景外观不变。
        if !self.icon.is_empty() {
            let size = self.icon_size.max(1.0);
            let ix = self.x + self.width - 24.0;
            let iy = self.y + (self.height - size) / 2.0;
            let decoded = crate::common::asset_image::peek_rgba(&self.icon)
                .or_else(|| crate::common::asset_image::load_rgba(&self.icon));
            if let Some(d) = decoded {
                let img = ImageData::new(Arc::clone(&d.data), d.width, d.height, ix, iy, size, size);
                render.draw_shape(Shape::Image(img));
                return;
            }
        }

        let icon_text = "📅";
        let icon_x = self.x + self.width - 24.0;
        let icon_y = self.y + (self.height - 12.0) / 2.0;
        let icon_shape = Text::new(icon_x as i32, icon_y as i32, icon_text.to_string())
            .with_font(Font::new(theme.font_family.clone(), 12.0));
        render.draw_shape(Shape::Text(ShapeAttr(icon_shape,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_arrow_color))))));
    }

    fn set_position(&mut self, x: f32, y: f32) { self.x = x; self.y = y; }
    fn set_size(&mut self, width: f32, height: f32) { self.width = width; self.height = height; }
    fn get_position(&self) -> (f32, f32) { (self.x, self.y) }
    fn get_size(&self) -> (f32, f32) { (self.width, self.height) }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

/// **日历选择器的清除能力（`clearable`）**：opt-in、只在收起态且有值时给入口，
/// 命中判定不看悬停（触屏也要能清），清除只清值不动浏览年月，
/// 且必须走新的 `Clear` 动作码而非沿用 `Close` 的「有选中值才派发 @change」口径。
#[cfg(test)]
mod tests {
    use super::*;

    const DP_X: f32 = 10.0;
    const DP_Y: f32 = 40.0;
    const DP_W: f32 = 200.0;
    const DP_H: f32 = 36.0;
    /// × 的几何中心（与 `clear_rect` 同源：右缘内缩 8、边长 16、垂直居中）
    const CLEAR_CX: f32 = DP_X + DP_W - 16.0 - 8.0 + 8.0;
    const CLEAR_CY: f32 = DP_Y + (DP_H - 16.0) / 2.0 + 8.0;

    /// 已选中 2026-09-29 的单选选择器
    fn picker() -> DatePicker {
        let mut dp = DatePicker::new(DP_X, DP_Y, DP_W, DP_H);
        dp.year = 2026;
        dp.month = 9;
        dp.selected_day = Some(29);
        dp.view_year = 2026;
        dp.view_month = 9;
        dp.display_text = "2026-09-29".to_string();
        dp
    }

    /// 默认关闭：点 × 位置应仍走「展开面板」的原路径，老项目零行为变化。
    #[test]
    fn clearable_off_keeps_legacy_expand_on_click() {
        let mut dp = picker();
        assert!(!dp.clearable, "clearable 应为 opt-in");
        assert!(!dp.is_clear_button_clicked(CLEAR_CX, CLEAR_CY));
        let action = dp.handle_click(CLEAR_CX, CLEAR_CY, 1);
        assert!(matches!(action, DatePickerClickAction::Open(_)), "未开启清除时该点应仍展开面板");
        assert_eq!(dp.selected_day, Some(29), "不应误清");
    }

    /// 有值才有清除入口；面板展开时也不给（输入框区域的点击专心用于收起面板）。
    #[test]
    fn clear_entry_requires_value_and_collapsed_panel() {
        let mut dp = picker();
        dp.clearable = true;
        assert!(dp.is_clear_button_clicked(CLEAR_CX, CLEAR_CY));

        dp.clear();
        assert!(!dp.is_clear_button_clicked(CLEAR_CX, CLEAR_CY), "空值时不应有清除入口");

        let mut dp2 = picker();
        dp2.clearable = true;
        dp2.is_expanded = true;
        assert!(!dp2.is_clear_button_clicked(CLEAR_CX, CLEAR_CY), "展开态不应有清除入口");
    }

    /// 命中区与绘制区同源：矩形两对角点命中，左移到日期文本区不命中。
    #[test]
    fn clear_hit_matches_draw_rect() {
        let mut dp = picker();
        dp.clearable = true;
        // clear_rect = [186,202] × [50,66]（右缘内缩 8、边长 16、在 36px 框内垂直居中）
        assert!(dp.is_clear_button_clicked(DP_X + DP_W - 24.0, DP_Y + 10.0), "左上角应命中");
        assert!(dp.is_clear_button_clicked(DP_X + DP_W - 8.0, DP_Y + 26.0), "右下角应命中");
        assert!(!dp.is_clear_button_clicked(DP_X + DP_W - 40.0, CLEAR_CY), "日期文本区不应命中");
    }

    /// `Clear` 动作码：单选清干净且不动浏览年月；范围模式连起止一并清。
    #[test]
    fn clear_action_empties_value_but_keeps_viewed_month() {
        let mut dp = picker();
        dp.clearable = true;
        dp.view_year = 2031;
        dp.view_month = 3;
        let action = dp.handle_click(CLEAR_CX, CLEAR_CY, 7);
        assert!(matches!(action, DatePickerClickAction::Clear), "命中 × 应返回 Clear而非展开/收起");
        assert_eq!(dp.selected_day, None);
        assert!(dp.display_text.is_empty());
        assert!(!dp.is_expanded, "清除不应顺带展开面板");
        assert_eq!((dp.view_year, dp.view_month), (2031, 3), "清除只清值，不动浏览年月");

        let mut rp = picker();
        rp.range = true;
        rp.clearable = true;
        rp.selected_day = None;
        rp.range_start = Some((2026, 9, 1));
        rp.range_end = Some((2026, 9, 9));
        rp.display_text = "2026-09-01 ~ 2026-09-09".to_string();
        assert!(rp.has_value());
        rp.clear();
        assert!(rp.range_start.is_none() && rp.range_end.is_none(), "范围模式应起止一并清空");
        assert!(!rp.has_value());
    }

    /// 只点了开始日期的半成品状态也算有值：否则既没清除入口、又只能展开面板才能重置。
    #[test]
    fn half_range_start_alone_is_clearable() {
        let mut dp = picker();
        dp.range = true;
        dp.clearable = true;
        dp.selected_day = None;
        dp.display_text.clear();
        dp.range_start = Some((2026, 9, 1));
        assert!(dp.has_value());
        assert!(dp.is_clear_button_clicked(CLEAR_CX, CLEAR_CY));
    }

    /// DSL 静态写法经工厂臂落字段，`{{}}` 绑定与设计器实时编辑走 `Widget::set_attr`，两通道同口径。
    #[test]
    fn dsl_clearable_reaches_field_via_factory_and_set_attr() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"DatePicker { clearable: true width: 200px height: 36px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("DatePicker 应创建成功");
        assert!(
            ptr.lock().unwrap().as_any().downcast_ref::<DatePicker>().unwrap().clearable,
            "`clearable: true` 应经工厂臂落字段"
        );

        // 未写 clearable 的老项目仍应保持关闭
        let plain = parse_layout(r#"DatePicker { width: 200px height: 36px }"#);
        let plain_layouts = huiyu_gui_ui::tree::locate::locate(&plain);
        let pptr = crate::component::widget::widget_trait::create_widget(&plain[0], &plain_layouts[0], 1.0)
            .expect("DatePicker 应创建成功");
        assert!(!pptr.lock().unwrap().as_any().downcast_ref::<DatePicker>().unwrap().clearable);

        // 运行期通道：派生宏按 bool 字段自动映射，无需手写分支
        let mut guard = pptr.lock().unwrap();
        guard.set_attr("clearable", "true");
        assert!(guard.as_any().downcast_ref::<DatePicker>().unwrap().clearable, "set_attr 应能开启清除能力");
        guard.set_attr("clearable", "false");
        assert!(!guard.as_any().downcast_ref::<DatePicker>().unwrap().clearable);
    }

    ///  顺手核销：右侧图标两属性此前只有字段与渲染、工厂臂没读 ⇒ `.ui` 里的静态写法全不生效。
    /// 静态（工厂）与运行期（绑定宏 `set_attr`）两条通道都要能把值送到字段上。
    #[test]
    fn dsl_icon_and_icon_size_reach_field_via_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            r#"DatePicker { icon: "assets/image/date.png" icon-size: 20px width: 200px height: 36px }"#,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("DatePicker 应创建成功");
        let guard = ptr.lock().unwrap();
        let dp = guard.as_any().downcast_ref::<DatePicker>().unwrap();
        assert_eq!(dp.icon, "assets/image/date.png", "`icon: \"…\"` 应经工厂臂落字段");
        assert_eq!(dp.icon_size, 20.0, "`icon-size: 20px` 应经工厂臂落字段（单位折算后）");
        drop(guard);

        // 未写图标时保持内置 emoji 与默认边长（老项目零行为变化）
        let plain = parse_layout(r#"DatePicker { width: 200px height: 36px }"#);
        let plain_layouts = huiyu_gui_ui::tree::locate::locate(&plain);
        let pptr = crate::component::widget::widget_trait::create_widget(&plain[0], &plain_layouts[0], 1.0)
            .expect("DatePicker 应创建成功");
        let pguard = pptr.lock().unwrap();
        let pdf = pguard.as_any().downcast_ref::<DatePicker>().unwrap();
        assert!(pdf.icon.is_empty(), "未写 icon 应为空串（画内置 📅）");
        assert_eq!(pdf.icon_size, 14.0, "未写 icon-size 应仍用默认 14");
    }

    /// 选中值是整族最干净的硬缺口（`year`/`month`/`selected_day`/`display_text`
    /// 全为 `#[bind(skip)]`，而工厂只按字面读静态 `year`/`month`/`day`）—— 选完日期后
    /// 任何属性变更引发整树重建，输入框就会清空、浏览月弹回今天。
    #[test]
    fn selected_date_survives_snapshot_restore_roundtrip() {
        let mut fresh = DatePicker::new(DP_X, DP_Y, DP_W, DP_H);
        assert!(fresh.runtime_state_snapshot(&[]).is_none(), "未选值 = DSL 初值，不交载荷");

        let dp = picker();
        let st = dp.runtime_state_snapshot(&[]).expect("已选值应交出载荷");
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.selected_day, Some(29));
        assert_eq!((fresh.year, fresh.month), (2026, 9));
        assert_eq!((fresh.view_year, fresh.view_month), (2026, 9), "浏览月不得弹回今天");
        assert_eq!(fresh.display_text, "2026-09-29");
    }

    /// 范围模式的起止与右面板浏览位一起搬：两处都是绑定宏不认的元组/独立字段，同样无通道。
    #[test]
    fn range_endpoints_and_second_panel_view_are_carried() {
        let mut dp = picker();
        dp.range = true;
        dp.selected_day = None;
        dp.range_start = Some((2026, 9, 1));
        dp.range_end = Some((2026, 9, 9));
        dp.view2_year = 2026;
        dp.view2_month = 10;
        dp.display_text = "2026-09-01 ~ 2026-09-09".to_string();
        let st = dp.runtime_state_snapshot(&[]).expect("有起止值应交出载荷");

        let mut fresh = DatePicker::new(DP_X, DP_Y, DP_W, DP_H);
        fresh.range = true;
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.range_start, Some((2026, 9, 1)));
        assert_eq!(fresh.range_end, Some((2026, 9, 9)));
        assert_eq!((fresh.view2_year, fresh.view2_month), (2026, 10));
    }

    /// `is_expanded` 故意不回注：面板是 Overlay，旧面板矩形与单元格命中信息
    /// 已随旧实例销毁，只把标志置上会画出一个「看得见但点不动」的面板。
    #[test]
    fn expanded_flag_is_deliberately_not_restored() {
        let mut dp = picker();
        dp.is_expanded = true;
        let st = dp.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = DatePicker::new(DP_X, DP_Y, DP_W, DP_H);
        fresh.restore_runtime_state(st);
        assert!(!fresh.is_expanded, "重建后应回到收起态");
        assert_eq!(fresh.display_text, "2026-09-29", "而选中值照常复位");
    }
}
