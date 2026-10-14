//! 日期选择器模块
//! 提供弹出式日期选择器：输入框 + 悬浮在最上层的日历面板（Overlay）
//! 点击输入框弹出日历面板，面板内可切换月份并点选日期，选中后自动收起

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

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

    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let (ty, tm, td) = Self::today();
        Self {
            x, y, width, height,
            year: ty,
            month: tm,
            selected_day: None,
            range: false,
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
                if row < 6 && col < 7 {
                    if let Some(d) = Self::cell_day_of_view(vy, vm, row * 7 + col) {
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
                DatePicker::render_panel(
                    render, panel_x, panel_y, panel_w,
                    view_year, view_month, view2_year, view2_month,
                    selected, (ty, tm, td),
                    hovered_cell, hover_prev, hover_next,
                    range_mode, anchor_key, end_key,
                );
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
    fn render_panel(
        render: &mut dyn Render,
        panel_x: f32,
        panel_y: f32,
        panel_w: f32,
        view_year: i32,
        view_month: u32,
        view2_year: i32,
        view2_month: u32,
        selected_day: Option<u32>,
        today: (i32, u32, u32),
        hovered_cell: Option<usize>,
        hover_prev: i32,
        hover_next: i32,
        range_mode: bool,
        anchor_key: Option<i64>,
        end_key: Option<i64>,
    ) {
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
        Self::render_month_column(
            render, panel_x, panel_y, col_w,
            view_year, view_month,
            if range_mode { None } else { selected_day },
            today, left_local_hover,
            hover_prev == 1, hover_next == 1,
            range_mode, anchor_key, end_key, band,
        );

        // 右列（仅范围模式）
        if range_mode {
            let right_local_hover = if h_panel == Some(1) { h_cell } else { None };
            Self::render_month_column(
                render, panel_x + col_w, panel_y, col_w,
                view2_year, view2_month,
                None, today, right_local_hover,
                hover_prev == 2, hover_next == 2,
                range_mode, anchor_key, end_key, band,
            );
        }
    }

    /// 渲染单个月历列（头部 + 星期 + 日期单元格，含范围高亮）
    fn render_month_column(
        render: &mut dyn Render,
        col_x: f32,
        panel_y: f32,
        col_w: f32,
        view_year: i32,
        view_month: u32,
        selected_day: Option<u32>,
        today: (i32, u32, u32),
        hovered_cell: Option<usize>,
        hover_prev: bool,
        hover_next: bool,
        range_mode: bool,
        anchor_key: Option<i64>,
        end_key: Option<i64>,
        band: Option<(i64, i64)>,
    ) {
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
                    && band.map_or(false, |(lo, hi)| cell_key >= lo && cell_key <= hi);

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

impl Widget for DatePicker {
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

        // 日历图标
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
