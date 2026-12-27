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
use crate::component::widget::widget_trait::{Widget, DndAuto};
use crate::component::widget::scrollview::ScrollAnimator;
use crate::event::KeyMods;
use std::cell::{Cell, RefCell};

///  缓存的单个【可视行（软换行后的一行）】像素布局。
/// `global_start` 为该可视行首字符在全文中的 char 索引；`char_x` 长度 = 行字符数 + 1，
/// `char_x[j]` 为行首起算前 `j` 个字符的累计像素宽（即第 `j` 个插入位的相对 x，与渲染测宽同源）。
#[derive(Clone, Debug)]
pub struct CachedTextRow {
    pub global_start: usize,
    pub char_x: Vec<f32>,
}

/// 多行文本输入框结构体
#[derive(Debug, huiyu_gui_macros::BindableWidget)]
pub struct TextArea {
    #[bind(skip)]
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
    /// 文本内容（单字符串，包含换行符；绑定时需反转义 \n 并同步光标，故不参与字段宏）
    #[bind(skip)]
    pub text: String,
    /// 光标位置（字符索引）
    #[bind(skip)]
    pub cursor: usize,
    /// 选择起始位置
    #[bind(skip)]
    pub selection_start: Option<usize>,
    /// 选择结束位置
    #[bind(skip)]
    pub selection_end: Option<usize>,
    /// 是否正在鼠标拖拽选择
    #[bind(skip)]
    pub is_dragging: bool,
    /// 拖拽选择的锚点（按下时光标位置）
    #[bind(skip)]
    pub drag_start_cursor: usize,
    /// 是否正在拖拽滚动条滑块
    #[bind(skip)]
    pub is_scrollbar_dragging: bool,
    /// 滚动条拖拽时指针相对滑块顶部的偏移
    #[bind(skip)]
    pub scrollbar_drag_offset: f32,
    pub font_size: f32,
    pub font_family: String,
    pub font_weight: String,
    /// 行高倍数
    pub line_height: f32,
    /// 是否获得焦点
    #[bind(skip)]
    pub is_focused: bool,
    #[bind(skip)]
    pub is_hovered: bool,
    #[bind("readonly")]
    pub is_readonly: bool,
    pub background_color: Option<ColorStyle>,
    #[bind("color")]
    pub foreground_color: Color,
    pub cursor_color: Color,
    pub selection_color: Color,
    pub placeholder: String,
    pub placeholder_color: Color,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
    /// 垂直滚动偏移
    #[bind(skip)]
    pub scroll_y: f32,
    /// 最近一次渲染算出的最大纵向滚动范围（content_h - visible_h，已 clamp ≥0）。
    /// 供滚轮等缺少 render 上下文的事件路径把 scroll_y 钳在上界：只钳下界会让内容未溢出
    /// （max_scroll=0）的只读框被滚轮无限推大 scroll_y，把文字整体推出裁剪区，表现为
    /// 「滚动后文字消失」。渲染每帧刷新，交互前必已就绪。
    #[bind(skip)]
    pub max_scroll_cache: Cell<f32>,
    /// 滚动动画状态机（渐进曲线 + 惯性）。由帧驱动 `advance_scroll_anim` 逐帧推进，
    /// `Cell` 承载以兼容 `&self` 探测；max 上下界用 `max_scroll_cache`（事件路径无 render 上下文）。
    #[bind(skip)]
    y_anim: Cell<ScrollAnimator>,
    /// 是否启用滚动渐进曲线（DSL `scroll-easing="off"` 可关）
    #[bind(skip)]
    pub smooth_enabled: bool,
    /// 是否启用滚动惯性（DSL `scroll-inertia="off"` 可关）
    #[bind(skip)]
    pub inertia_enabled: bool,
    /// IME预编辑文本
    #[bind(skip)]
    pub ime_preedit: Option<String>,
    /// 可见行数（0 表示使用 height）
    pub rows: u32,
    /// 是否自动换行
    pub wrap: bool,
    /// 最大字符数限制
    pub maxlength: Option<usize>,
    /// 是否允许右下角拖拽调整大小
    pub resize: bool,
    /// 是否正在拖拽调整大小
    #[bind(skip)]
    pub is_resizing: bool,
    /// 拖拽起始时鼠标 x
    #[bind(skip)]
    resize_start_mx: f32,
    /// 拖拽起始时鼠标 y
    #[bind(skip)]
    resize_start_my: f32,
    /// 拖拽起始时组件宽度
    #[bind(skip)]
    resize_start_w: f32,
    /// 拖拽起始时组件高度
    #[bind(skip)]
    resize_start_h: f32,
    /// 获得焦点瞬间的文本快照，用于失焦时判断内容是否改变以决定是否派发 @change
    #[bind(skip)]
    pub text_on_focus: String,
    /// Web 端已发起异步粘贴读取、等待 [`UiMessage::PasteResult`] 回投的标记
    /// （浏览器剪贴板读取只能经 Promise，无法在同步按键处理内完成）
    #[bind(skip)]
    pub paste_pending: bool,
    /// **advice §7.2**：用户是否「正在编辑」本框（闩锁位，与 [`Input::editing`] 同语义）。
    ///
    /// 多行框同样有 `text: {{…}}` 通道，同样会在绑定重放里被旧模型盖掉正在敲的内容，
    /// 故把 Input 侧的编辑闩镜像过来——否则「单行受保护、多行被盖」的口径分裂比没有保护更糟。
    ///
    /// 生命周期（全部收在本文件内）：**置位**于各编辑原语真正落笔处；**复位**于焦点进出与
    /// 一次被接受的文本推入；**消费**仅在 `{{}}` 绑定重放作用域内（
    /// [`crate::ui::widget_factory::should_guard_text_edit`]）。
    #[bind(skip)]
    pub editing: bool,
    /// 上一次「自动滚动到光标」时的光标 char 索引。
    /// 仅当光标相对该值发生变化（键盘/输入/点击移动）时，`update_scroll` 才把视图滚动到
    /// 保证光标可见；否则只把偏移限制在合法范围。借此区分「用户手动拖滚动条」与「光标移动」，
    /// 避免每帧把滚动条强行拉回光标位置导致手动滚动被立即复位。
    #[bind(skip)]
    auto_scroll_cursor: usize,
    /// 程序化改文本（`set_text` / 绑定回灌 `value: {{field}}`）后视图的行为。
    /// `keep`（缺省）＝视图原地不动（旧语义，零回归）；`end`＝写完滚到底；`caret`＝写完滚到光标。
    /// DSL 属性名 `scroll-on-set`（工厂 `create_widget` 消费，同 `scroll-easing` 口径）。缺省时
    /// 与「不聚焦就只 clamp、不跟光标」（`widget_trait` 每帧路径）这一既有有意语义完全一致。
    #[bind(skip)]
    pub scroll_on_set: String,
    /// 最近一次渲染时计算的可视行（软换行后）全局字符区间 [start, end)。
    /// 供上下方向键按「可视行」而非「逻辑行」导航（长行软换行后也能逐行移动）。
    /// 渲染每帧刷新，交互前必已就绪；为空时回退到逻辑行导航。
    cached_rows: RefCell<Vec<(usize, usize)>>,
    ///  最近一次渲染缓存的【逐可视行像素布局】：行首全局 char 索引 + 各插入位相对行首的像素 x。
    /// 拖拽总线的 `hit_drag_item`/`drop_index_at`/`dnd_auto_drop` 无 `render` 上下文，据此缓存把
    /// `(x,y)↔光标 char 索引` 与选区包围盒反算出来（无需重测文本）。渲染每帧刷新，交互前必已就绪。
    #[bind(skip)]
    cached_layout: RefCell<Vec<CachedTextRow>>,
    cursor_visible: Cell<bool>,
    /// 光标闪烁帧计数器
    cursor_blink_counter: Cell<u32>,
    /// 光标闪烁间隔（帧数）
    #[bind(skip)]
    cursor_blink_interval: u32,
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
            is_dragging: false,
            drag_start_cursor: 0,
            is_scrollbar_dragging: false,
            scrollbar_drag_offset: 0.0,
            font_size: 13.0,
            font_family: "sans-serif".to_string(),
            font_weight: "normal".to_string(),
            line_height: 1.4,
            is_focused: false,
            is_hovered: false,
            is_readonly: false,
            background_color: Some(ColorStyle::Color(theme.input_bg_normal)),
            foreground_color: theme.input_fg_color,
            cursor_color: theme.input_cursor_color,
            selection_color: theme.input_selection_color,
            placeholder: "请输入内容...".to_string(),
            placeholder_color: theme.input_placeholder_color,
            border_width: None,
            border_color: None,
            border_radius: 4.0,
            scroll_y: 0.0,
            max_scroll_cache: Cell::new(0.0),
            y_anim: Cell::new(ScrollAnimator::new()),
            smooth_enabled: true,
            inertia_enabled: true,
            ime_preedit: None,
            rows: 0,
            wrap: true,
            maxlength: None,
            resize: false,
            is_resizing: false,
            resize_start_mx: 0.0,
            resize_start_my: 0.0,
            resize_start_w: 0.0,
            resize_start_h: 0.0,
            text_on_focus: String::new(),
            paste_pending: false,
            editing: false,
            auto_scroll_cursor: 0,
            scroll_on_set: "keep".to_string(),
            cached_rows: RefCell::new(Vec::new()),
            cached_layout: RefCell::new(Vec::new()),
            cursor_visible: Cell::new(true),
            cursor_blink_counter: Cell::new(0),
            cursor_blink_interval: 10,
        }
    }
}

impl TextArea {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_text(&mut self, text: &str) {
        let s = if let Some(max) = self.maxlength {
            text.chars().take(max).collect::<String>()
        } else {
            text.to_string()
        };
        self.text = s;
        self.cursor = self.text.chars().count();
        self.selection_start = None;
        self.selection_end = None;
        // 按 `scroll-on-set` 决定写完后的视图行为。缺省 `keep` 什么都不做，
        // 与「未聚焦只 clamp、不跟光标」的既有有意语义一致（零回归）；构建期缓存未就绪时
        // `scroll_to_*` 借 `max_scroll_cache=0` 自然落回顶部，不误滚。
        match self.scroll_on_set.as_str() {
            "end" => self.scroll_to_end(),
            "caret" => self.scroll_to_cursor(),
            _ => {}
        }
        // 这是一次**主动推入**且必然落笔（无早退），框内内容已与来者一致 ⇒ 编辑闩解除。
        self.editing = false;
    }

    /// **advice §7.2**：记下「用户刚改过框内文本」（各编辑原语在真正落笔后调用，幂等）。
    ///
    /// 漏置一处只会退化成改动前的「照旧盖框」，不会引入新行为。
    fn mark_edited(&mut self) {
        self.editing = true;
    }

    /// 本框当前是否处于「用户正在编辑」态（焦点内且自上次推入后改过文本）。
    ///
    /// 应用侧可用 `global_api::peek_widget_by_id::<TextArea, _, _>("框的 id", |t| t.is_editing())`
    /// 只读查询（不标脏、不逼出重绘）。
    pub fn is_editing(&self) -> bool {
        self.is_focused && self.editing
    }

    pub fn insert_char(&mut self, c: char) {
        if self.is_readonly { return; }
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
        }
        if let Some(max) = self.maxlength
            && self.text.chars().count() >= max { return; }
        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.insert(byte_idx, c);
        self.cursor += 1;
        self.mark_edited();
    }

    pub fn insert_newline(&mut self) {
        self.insert_char('\n');
    }

    pub fn backspace(&mut self) {
        if self.is_readonly { return; }
        // 有非空选区 → 优先删除选区，且必须在「光标边界守卫」之前判断：
        // 否则当选区锚点落在文本开头（如从末尾向前 Shift+方向键 / 拖拽选中，cursor==0）时，
        // 下面的 cursor==0 守卫会提前 return，导致全选后按 Backspace 删不掉。
        if self.has_nonempty_selection() {
            self.delete_selection();
            return;
        }
        if self.cursor == 0 { return; }
        let byte_idx = self.char_index_to_byte(self.cursor - 1);
        self.text.remove(byte_idx);
        self.cursor -= 1;
        self.mark_edited();
    }

    pub fn delete(&mut self) {
        if self.is_readonly { return; }
        // 同 backspace：有非空选区先删选区，且置于边界守卫之前。
        // select_all 会把 cursor 置为文本末尾 len，此时 cursor>=char_count 守卫若先行判定
        // 会直接 return → 全选后按 Delete 删不掉（本 bug 的典型触发路径）。
        if self.has_nonempty_selection() {
            self.delete_selection();
            return;
        }
        let char_count = self.text.chars().count();
        if self.cursor >= char_count { return; }
        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.remove(byte_idx);
        self.mark_edited();
    }

    /// 是否存在「非空」选区（起终点均已是 Some 且不相等）。
    /// 空选区（start==end）不算，交由普通的前/后删字符逻辑处理。
    fn has_nonempty_selection(&self) -> bool {
        match (self.selection_start, self.selection_end) {
            (Some(s), Some(e)) => s != e,
            _ => false,
        }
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
            // 只有真删掉东西才算「用户改过文本」——空选区（start==end）不算。
            self.mark_edited();
        }
        self.selection_start = None;
        self.selection_end = None;
    }

    /// 获取文本行列表（不含自动换行）
    fn get_lines(&self) -> Vec<&str> {
        self.text.split('\n').collect()
    }

    /// 获取自动换行后的行列表，每行包含 (文本, 是否为软换行)
    fn get_wrapped_lines(&self, render: &dyn Render) -> Vec<(String, bool)> {
        let border_w = self.border_width.unwrap_or(1.0);
        let text_width = self.width - self.padding_left - self.padding_right - 2.0 * border_w;
        if text_width <= 0.0 || !self.wrap {
            // 不换行：每行一个
            return self.get_lines().iter().map(|l| (l.to_string(), false)).collect();
        }

        let mut result = Vec::new();
        for line in self.get_lines() {
            if line.is_empty() {
                result.push((String::new(), false));
                continue;
            }
            let line_width = render.get_text_width(line, self.font_size);
            if line_width <= text_width {
                result.push((line.to_string(), false));
                continue;
            }
            // 需要自动换行：逐字符拆分
            let chars: Vec<char> = line.chars().collect();
            let mut start = 0;
            while start < chars.len() {
                let mut end = chars.len();
                // 二分查找最大不超宽的子串
                let mut lo = start + 1;
                let mut hi = chars.len();
                while lo <= hi {
                    let mid = (lo + hi) / 2;
                    let sub: String = chars[start..mid].iter().collect();
                    let w = render.get_text_width(&sub, self.font_size);
                    if w <= text_width {
                        lo = mid + 1;
                        end = mid;
                    } else {
                        hi = mid - 1;
                    }
                }
                if end <= start {
                    end = start + 1; // 至少一个字符
                }
                let sub: String = chars[start..end.min(chars.len())].iter().collect();
                let is_soft_wrap = end < chars.len();
                result.push((sub, is_soft_wrap));
                start = end;
            }
        }
        result
    }

    /// 计算每个【可视行（软换行后的一行）】对应的全局字符区间 [start, end)（end 不含换行符）。
    /// 与 `get_wrapped_lines` 使用同一套二分切分逻辑，保证行划分一致。
    /// 供上下方向键按可视行导航：长逻辑行被软换行成多行时，Up/Down 能在这些行之间移动。
    fn compute_row_ranges(&self, render: &dyn Render) -> Vec<(usize, usize)> {
        let border_w = self.border_width.unwrap_or(1.0);
        let avail = self.width - self.padding_left - self.padding_right - 2.0 * border_w;
        let mut rows = Vec::new();
        let mut global = 0usize; // 当前逻辑行首字符的全局 char 索引
        for line in self.get_lines() {
            let line_len = line.chars().count();
            let need_wrap = self.wrap
                && avail > 0.0
                && line_len > 0
                && render.get_text_width(line, self.font_size) > avail;
            if !need_wrap {
                rows.push((global, global + line_len));
            } else {
                let chars: Vec<char> = line.chars().collect();
                let mut start = 0usize;
                while start < chars.len() {
                    let mut end = chars.len();
                    let mut lo = start + 1;
                    let mut hi = chars.len();
                    while lo <= hi {
                        let mid = (lo + hi) / 2;
                        let sub: String = chars[start..mid].iter().collect();
                        if render.get_text_width(&sub, self.font_size) <= avail {
                            lo = mid + 1;
                            end = mid;
                        } else {
                            hi = mid - 1;
                        }
                    }
                    if end <= start {
                        end = start + 1;
                    }
                    let end = end.min(chars.len());
                    rows.push((global + start, global + end));
                    start = end;
                }
            }
            global += line_len + 1; // +1 for '\n'
        }
        rows
    }

    // =====  文字选区拖拽：像素布局缓存与无 render 反算 =====

    /// 计算逐可视行的像素布局（与 `compute_row_ranges` 同一套二分切分，保证行划分一致），
    /// 每行附带「行首起算的前 j 个字符累计像素宽」，供拖拽总线在无 `render` 时反算光标与选区包围盒。
    fn compute_pixel_layout(&self, render: &dyn Render) -> Vec<CachedTextRow> {
        let border_w = self.border_width.unwrap_or(1.0);
        let avail = self.width - self.padding_left - self.padding_right - 2.0 * border_w;
        let mut rows: Vec<CachedTextRow> = Vec::new();
        let mut global = 0usize;
        for line in self.get_lines() {
            let chars: Vec<char> = line.chars().collect();
            let line_len = chars.len();
            let need_wrap = self.wrap
                && avail > 0.0
                && line_len > 0
                && render.get_text_width(line, self.font_size) > avail;
            if !need_wrap {
                rows.push(CachedTextRow { global_start: global, char_x: self.prefix_widths(render, &chars, 0, line_len) });
            } else {
                let mut start = 0usize;
                while start < line_len {
                    let mut end = line_len;
                    let mut lo = start + 1;
                    let mut hi = line_len;
                    while lo <= hi {
                        let mid = (lo + hi) / 2;
                        let sub: String = chars[start..mid].iter().collect();
                        if render.get_text_width(&sub, self.font_size) <= avail {
                            lo = mid + 1;
                            end = mid;
                        } else {
                            hi = mid - 1;
                        }
                    }
                    if end <= start {
                        end = start + 1;
                    }
                    let end = end.min(line_len);
                    rows.push(CachedTextRow { global_start: global + start, char_x: self.prefix_widths(render, &chars, start, end) });
                    start = end;
                }
            }
            global += line_len + 1; // +1 for '\n'
        }
        rows
    }

    /// 前缀累计像素宽：返回长度 `to-from+1` 的数组，`[j]` = `chars[from..from+j]` 的像素宽（与渲染测宽同源）。
    fn prefix_widths(&self, render: &dyn Render, chars: &[char], from: usize, to: usize) -> Vec<f32> {
        let mut v = Vec::with_capacity(to - from + 1);
        v.push(0.0);
        for j in (from + 1)..=to {
            let sub: String = chars[from..j].iter().collect();
            v.push(render.get_text_width(&sub, self.font_size));
        }
        v
    }

    /// 文本块左上角（屏幕绝对坐标，已扣内边距/边框、含纵向滚动）与行高——与 `set_cursor_from_click` 同一几何口径。
    fn text_origin_and_line_h(&self) -> (f32, f32, f32) {
        let border_w = self.border_width.unwrap_or(1.0);
        let text_x = self.x + self.padding_left + border_w;
        let text_top = self.y + self.padding_top + border_w - self.scroll_y;
        let line_h = self.font_size * self.line_height;
        (text_x, text_top, line_h)
    }

    /// 由屏幕坐标 `(click_x, click_y)` 反算光标 char 索引（用 `cached_layout`，无需 render）；缓存未就绪返回 `None`。
    fn caret_at_cached(&self, click_x: f32, click_y: f32) -> Option<usize> {
        let layout = self.cached_layout.borrow();
        if layout.is_empty() {
            return None;
        }
        let (text_x, text_top, line_h) = self.text_origin_and_line_h();
        let rel_y = click_y - text_top;
        let row_f = (rel_y / line_h).floor();
        let row_idx = if row_f <= 0.0 { 0usize } else { (row_f as usize).min(layout.len() - 1) };
        let row = &layout[row_idx];
        let rel_x = click_x - text_x;
        let mut best = 0usize;
        let mut best_diff = (rel_x - row.char_x.first().copied().unwrap_or(0.0)).abs();
        for (j, &cx) in row.char_x.iter().enumerate() {
            let d = (rel_x - cx).abs();
            if d < best_diff {
                best_diff = d;
                best = j;
            }
        }
        Some(row.global_start + best)
    }

    /// 给定 char 索引求其插入位的屏幕坐标 `(x_abs, y_top_abs, line_h)`；缓存未就绪返回 `None`。
    fn caret_screen(&self, global_idx: usize) -> Option<(f32, f32, f32)> {
        let layout = self.cached_layout.borrow();
        if layout.is_empty() {
            return None;
        }
        let (text_x, text_top, line_h) = self.text_origin_and_line_h();
        let total = self.text.chars().count();
        let idx = global_idx.min(total);
        for (ri, row) in layout.iter().enumerate() {
            let row_chars = row.char_x.len().saturating_sub(1);
            if idx >= row.global_start && idx <= row.global_start + row_chars {
                let local = (idx - row.global_start).min(row_chars);
                let x_abs = text_x + row.char_x.get(local).copied().unwrap_or(0.0);
                let y_abs = text_top + ri as f32 * line_h;
                return Some((x_abs, y_abs, line_h));
            }
        }
        // 越界回退到最后一行行尾
        let ri = layout.len() - 1;
        let row = &layout[ri];
        let local = row.char_x.len().saturating_sub(1);
        Some((text_x + row.char_x.get(local).copied().unwrap_or(0.0), text_top + ri as f32 * line_h, line_h))
    }

    /// 当前非空选区的屏幕包围盒 `(x, y, w, h)`；无选区或缓存未就绪返回 `None`。
    fn selection_screen_rect(&self) -> Option<(f32, f32, f32, f32)> {
        let (s, e) = (self.selection_start?, self.selection_end?);
        if s == e {
            return None;
        }
        let (mn, mx) = if s < e { (s, e) } else { (e, s) };
        let p1 = self.caret_screen(mn)?;
        let p2 = self.caret_screen(mx)?;
        let left = p1.0.min(p2.0);
        let right = p1.0.max(p2.0);
        let top = p1.1.min(p2.1);
        let bottom = (p1.1 + p1.2).max(p2.1 + p2.2);
        Some((left, top, (right - left).max(1.0), (bottom - top).max(1.0)))
    }

    /// 供注册表按下链判定：按下点 `(x,y)` 是否应作为「拖起当前选区」交给 DnD 总线（而非原生扩展选区）。
    pub fn press_starts_text_drag(&self, x: f32, y: f32) -> bool {
        if !self.has_nonempty_selection() {
            return false;
        }
        self.selection_screen_rect()
            .map(|(rx, ry, rw, rh)| x >= rx && x <= rx + rw && y >= ry && y <= ry + rh)
            .unwrap_or(false)
    }

    /// 为一个【可视行（软换行后的一行）】绘制与选区 [sel_min, sel_max) 相交部分的高亮矩形。
    /// `row_text` 为该可视行的文本内容，`row_global_start` 为其首字符在全文中的 char 索引，
    /// `wrapped_idx` 为该可视行在换行后的行号（用于计算 y）。x 偏移以本行行首为基准，
    /// 因此续行（软换行后的第二行）也能正确地从左侧起算高亮。
    #[allow(clippy::too_many_arguments)]
    fn draw_selection_segment(
        &self,
        render: &mut dyn Render,
        clip_rect: &Rect,
        row_text: &str,
        row_global_start: usize,
        sel_min: usize,
        sel_max: usize,
        wrapped_idx: usize,
        text_x: f32,
        text_start_y: f32,
        line_h: f32,
    ) {
        let row_global_end = row_global_start + row_text.chars().count();
        let sel_start = sel_min.max(row_global_start);
        let sel_end = sel_max.min(row_global_end);
        if sel_start >= sel_end {
            return;
        }
        let rel_before = sel_start - row_global_start;
        let rel_end = sel_end - row_global_start;
        let before: String = row_text.chars().take(rel_before).collect();
        let sel_text: String = row_text.chars().skip(rel_before).take(rel_end - rel_before).collect();
        let before_width = render.get_text_width(&before, self.font_size);
        let sel_width = render.get_text_width(&sel_text, self.font_size);
        let sel_y = text_start_y + wrapped_idx as f32 * line_h;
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

    /// 获取光标所在行和列（字符偏移，非字节偏移）
    fn cursor_line_col(&self) -> (usize, usize) {
        let chars: Vec<char> = self.text.chars().take(self.cursor).collect();
        let line = chars.iter().filter(|&&c| c == '\n').count();
        let col = match chars.iter().rposition(|&c| c == '\n') {
            Some(idx) => chars.len() - idx - 1,
            None => chars.len(),
        };
        (line, col)
    }

    /// 获取光标在自动换行后的行索引
    fn cursor_wrapped_line(&self, render: &dyn Render) -> usize {
        let (logical_line, col) = self.cursor_line_col();
        let lines = self.get_lines();
        let border_w = self.border_width.unwrap_or(1.0);
        let text_width = self.width - self.padding_left - self.padding_right - 2.0 * border_w;

        let mut wrapped_line_idx = 0;
        for (i, line) in lines.iter().enumerate() {
            if i == logical_line {
                // 在当前逻辑行中找到光标所在的换行行
                if text_width <= 0.0 || !self.wrap || line.is_empty() {
                    return wrapped_line_idx;
                }
                let line_width = render.get_text_width(line, self.font_size);
                if line_width <= text_width {
                    return wrapped_line_idx;
                }
                // 需要找到光标 col 对应的换行行
                let chars: Vec<char> = line.chars().collect();
                let mut start = 0;
                while start < chars.len() {
                    let mut end = chars.len();
                    let mut lo = start + 1;
                    let mut hi = chars.len();
                    while lo <= hi {
                        let mid = (lo + hi) / 2;
                        let sub: String = chars[start..mid].iter().collect();
                        let w = render.get_text_width(&sub, self.font_size);
                        if w <= text_width {
                            lo = mid + 1;
                            end = mid;
                        } else {
                            hi = mid - 1;
                        }
                    }
                    if end <= start {
                        end = start + 1;
                    }
                    let end = end.min(chars.len());
                    if col >= start && col <= end {
                        return wrapped_line_idx;
                    }
                    if col > end {
                        wrapped_line_idx += 1;
                        start = end;
                    } else {
                        return wrapped_line_idx;
                    }
                }
                return wrapped_line_idx;
            }
            // 计算该逻辑行占多少换行行
            if text_width > 0.0 && self.wrap && !line.is_empty() {
                let line_width = render.get_text_width(line, self.font_size);
                if line_width > text_width {
                    let chars: Vec<char> = line.chars().collect();
                    let mut start = 0;
                    while start < chars.len() {
                        let mut end = chars.len();
                        let mut lo = start + 1;
                        let mut hi = chars.len();
                        while lo <= hi {
                            let mid = (lo + hi) / 2;
                            let sub: String = chars[start..mid].iter().collect();
                            let w = render.get_text_width(&sub, self.font_size);
                            if w <= text_width {
                                lo = mid + 1;
                                end = mid;
                            } else {
                                hi = mid - 1;
                            }
                        }
                        if end <= start { end = start + 1; }
                        start = end.min(chars.len());
                        wrapped_line_idx += 1;
                    }
                } else {
                    wrapped_line_idx += 1;
                }
            } else {
                wrapped_line_idx += 1;
            }
        }
        wrapped_line_idx
    }

    /// 计算内容总高度（考虑自动换行）
    fn content_height(&self, render: &dyn Render) -> f32 {
        let wrapped_lines = self.get_wrapped_lines(render);
        let line_h = self.font_size * self.line_height;
        wrapped_lines.len() as f32 * line_h
    }

    /// 根据 rows 属性计算高度
    pub fn calc_height_from_rows(&self) -> f32 {
        if self.rows > 0 {
            let line_h = self.font_size * self.line_height;
            let border_w = self.border_width.unwrap_or(1.0);
            self.rows as f32 * line_h + self.padding_top + self.padding_bottom + 2.0 * border_w
        } else {
            self.height
        }
    }

    /// 计算最大滚动偏移
    pub fn max_scroll(&self, render: &dyn Render) -> f32 {
        let content_h = self.content_height(render);
        let border_w = self.border_width.unwrap_or(1.0);
        let visible_h = self.height - self.padding_top - self.padding_bottom - 2.0 * border_w;
        (content_h - visible_h).max(0.0)
    }

    /// 更新滚动偏移，确保光标可见。
    ///
    /// 关键：仅当光标相对 `auto_scroll_cursor` 发生变化（键盘/输入/点击移动）时才把视图滚动到
    /// 光标处；若光标未动（用户在拖拽滚动条 / 无操作），只把 scroll_y 限制在合法范围后原样保留。
    /// 否则每帧无条件按光标复位，会让手动拖动的滚动条立刻被拉回光标位置（表现为「滚动条不管用」）。
    pub fn update_scroll(&mut self, render: &dyn Render) -> f32 {
        let max_scroll = self.max_scroll(render);
        if self.cursor == self.auto_scroll_cursor {
            self.scroll_y = self.scroll_y.clamp(0.0, max_scroll);
            return self.scroll_y;
        }

        let cursor_line = self.cursor_wrapped_line(render);
        let line_h = self.font_size * self.line_height;
        let cursor_y = cursor_line as f32 * line_h;
        let visible_h = self.visible_height();

        let mut scroll = self.scroll_y;
        if cursor_y - scroll + line_h > visible_h {
            scroll = cursor_y + line_h - visible_h;
        }
        if cursor_y < scroll {
            scroll = cursor_y;
        }
        let scroll = scroll.clamp(0.0, max_scroll);
        self.auto_scroll_cursor = self.cursor;
        self.scroll_y = scroll;
        // 光标跟随为瞬时落位语义：取消动画避免旧 target 把视图拉回
        self.y_anim.get_mut().cancel();
        scroll
    }

    /// 把视图滚到底的公开运行期入口（无需 `&dyn Render`）。
    ///
    /// 背景：光标跟随滚动（`update_scroll`）只在聚焦时跑，`max_scroll`/`update_scroll` 又都要
    /// `render` 上下文，业务侧拿不到 ⇒ 无法把非自发的文本变更（如点诊断项追加一行）滚到可见处。
    /// 本方法不依赖 `render`：把一个足够大的越界定值交给每帧 `widget_trait` 那条 `scroll_y.clamp(0.0,
    /// max_scroll)` 落回真正底部。定值取 `1e7` 不取 `f32::MAX`：滚动条几何里 `scroll_y / max_scroll * 行程`
    /// 万一抢在 clamp 之前算一帧，`f32::MAX` 会溢出成 `inf`。同时同步 `auto_scroll_cursor`、取消旧动画，
    /// 避免下一帧聚焦分支把刚落到底的视图又拉回光标处。
    pub fn scroll_to_end(&mut self) {
        // 用渲染缓存里的真实上界而非 1e7 哨兵：部分布局路径（如 Splitter 下的只读日志框）
        // 的 update_scroll_offsets 与绑定重放同帧错序，哨兵来不及被 clamp 就被 render 拿去
        // 做 text_start_y，整段文字被推到裁剪区外，表现为「控制台空白」。
        // 有界落底既不空白，也让鼠标点选 / 拖选坐标与 scroll_y 保持一致。
        self.scroll_y = self.max_scroll_cache.get().max(0.0);
        self.auto_scroll_cursor = self.cursor;
        self.y_anim.get_mut().cancel();
    }

    /// 把视图滚到光标可见的公开运行期入口（无需 `&dyn Render`）。
    ///
    /// 与 `scroll_to_end`（“到底”）不同，本方法语义为“滚到光标”，对中途插入、选区跳转同样成立。
    /// 无 `render` 时光标所在【可视行】行号取自渲染缓存 `cached_layout`（软换行后行号，与渲染测宽同源）；
    /// 缓存未就绪（尚未渲染）时回退到【逻辑行】近似（长行软换行会有偏差，已如实登记）。算得 cursor_y 后
    /// 复用与 `update_scroll` 同一跟光标公式，钳位用 `max_scroll_cache`（事件路径无 render）。
    pub fn scroll_to_cursor(&mut self) {
        let line_h = self.font_size * self.line_height;
        let cursor_y = match self.cursor_wrapped_row() {
            Some(row) => row as f32 * line_h,
            None => self.cursor_line_col().0 as f32 * line_h,
        };
        let max = self.max_scroll_cache.get();
        let visible_h = self.visible_height();
        let mut scroll = self.scroll_y;
        if cursor_y - scroll + line_h > visible_h {
            scroll = cursor_y + line_h - visible_h;
        }
        if cursor_y < scroll {
            scroll = cursor_y;
        }
        self.scroll_y = scroll.clamp(0.0, max);
        self.auto_scroll_cursor = self.cursor;
        self.y_anim.get_mut().cancel();
    }

    /// 用渲染缓存 `cached_layout` 把光标索引映回其所在【软换行后可视行】行号（无 `render`）；
    /// 缓存未就绪时返回 `None`（调用方回退逻辑行近似）。与 `caret_screen` 同一行归属口径。
    fn cursor_wrapped_row(&self) -> Option<usize> {
        let layout = self.cached_layout.borrow();
        if layout.is_empty() {
            return None;
        }
        let total = self.text.chars().count();
        let idx = self.cursor.min(total);
        for (ri, row) in layout.iter().enumerate() {
            let row_chars = row.char_x.len().saturating_sub(1);
            if idx >= row.global_start && idx <= row.global_start + row_chars {
                return Some(ri);
            }
        }
        Some(layout.len() - 1)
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
            // 失焦先上屏 IME 合成串，避免「灰字幽灵 + 模型为空」（与 Input 同口径）。
            self.finalize_ime_preedit(true);
            // 失焦时隐藏光标
            self.cursor_visible.set(false);
        }
        // **advice §7.2**：焦点即闩的边界——获焦意味着「用户接下来可能改」，此刻框内仍是模型的
        // 原样，不该被判定为「正在编辑」；失焦意味着「说完了」，此后的模型推入照旧落框。放在末尾
        // 是为了盖过上一步 `finalize_ime_preedit` 内部 `insert_char` 的置位（上屏≠用户还在编辑）。
        self.editing = false;
    }

    /// 帧同步驱动光标闪烁，由 tick_loading_widgets 每帧调用
    /// 返回 true 表示光标可见性发生了变化
    pub fn tick_cursor(&self) -> bool {
        if !self.is_focused {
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

    pub fn set_ime_preedit(&mut self, preedit: Option<String>) {
        self.ime_preedit = preedit;
    }

    pub fn commit_ime_text(&mut self, text: &str) {
        for c in text.chars() {
            self.insert_char(c);
        }
        self.ime_preedit = None;
    }

    /// 失焦 / 回调派发前对 IME 合成串做收尾（语义与 [`Input::finalize_ime_preedit`] 一致）。
    /// 幂等：`take()` 令重复调用第二次即空转。返回是否曾有非空合成串（据此标脏 / 重绘）。
    pub fn finalize_ime_preedit(&mut self, commit: bool) -> bool {
        let preedit = match self.ime_preedit.take() {
            Some(p) if !p.is_empty() => p,
            _ => return false,
        };
        if commit {
            for c in preedit.chars() {
                self.insert_char(c);
            }
        }
        true
    }

    /// 处理鼠标点击设置光标位置
    pub fn set_cursor_from_click(&mut self, click_x: f32, click_y: f32, render: &dyn Render) {
        let border_w = self.border_width.unwrap_or(1.0);
        let text_x = self.x + self.padding_left + border_w;
        let text_y = self.y + self.padding_top + border_w;
        let line_h = self.font_size * self.line_height;

        let relative_y = click_y - text_y + self.scroll_y;
        let wrapped_line_idx = (relative_y / line_h).floor() as usize;
        let wrapped_lines = self.get_wrapped_lines(render);
        let wrapped_line_idx = wrapped_line_idx.min(wrapped_lines.len().saturating_sub(1));

        let relative_x = click_x - text_x;

        // 将 wrapped_line_idx 映射回逻辑行和列
        let mut logical_line = 0;
        let mut char_offset_in_line = 0;
        let mut current_wrapped = 0;

        let lines = self.get_lines();
        for (i, line) in lines.iter().enumerate() {
            let line_width = render.get_text_width(line, self.font_size);
            let text_width = self.width - self.padding_left - self.padding_right - 2.0 * border_w;

            if self.wrap && text_width > 0.0 && line_width > text_width && !line.is_empty() {
                // 该逻辑行有多行换行
                let chars: Vec<char> = line.chars().collect();
                let mut start = 0;
                while start < chars.len() {
                    let mut end = chars.len();
                    let mut lo = start + 1;
                    let mut hi = chars.len();
                    while lo <= hi {
                        let mid = (lo + hi) / 2;
                        let sub: String = chars[start..mid].iter().collect();
                        let w = render.get_text_width(&sub, self.font_size);
                        if w <= text_width {
                            lo = mid + 1;
                            end = mid;
                        } else {
                            hi = mid - 1;
                        }
                    }
                    if end <= start { end = start + 1; }
                    let end = end.min(chars.len());

                    if current_wrapped == wrapped_line_idx {
                        logical_line = i;
                        // 在这个子行中找到最近的位置
                        let sub_chars: Vec<char> = chars[start..end].iter().copied().collect();
                        let mut best_pos = 0;
                        let mut best_diff = relative_x.abs();
                        for j in 0..=sub_chars.len() {
                            let text_before: String = sub_chars.iter().take(j).collect();
                            let w = render.get_text_width(&text_before, self.font_size);
                            let diff = (relative_x - w).abs();
                            if diff < best_diff {
                                best_diff = diff;
                                best_pos = j;
                            }
                        }
                        char_offset_in_line = start + best_pos;
                        break;
                    }
                    current_wrapped += 1;
                    start = end;
                }
            } else {
                // 该逻辑行只有一行
                if current_wrapped == wrapped_line_idx {
                    logical_line = i;
                    let chars: Vec<char> = line.chars().collect();
                    let mut best_pos = 0;
                    let mut best_diff = relative_x.abs();
                    for j in 0..=chars.len() {
                        let text_before: String = chars.iter().take(j).collect();
                        let w = render.get_text_width(&text_before, self.font_size);
                        let diff = (relative_x - w).abs();
                        if diff < best_diff {
                            best_diff = diff;
                            best_pos = j;
                        }
                    }
                    char_offset_in_line = best_pos;
                    break;
                }
                current_wrapped += 1;
            }
        }

        // 将逻辑行+列转为全局字符索引
        let mut global_idx = 0;
        for (i, line) in lines.iter().enumerate() {
            if i == logical_line {
                global_idx += char_offset_in_line;
                break;
            }
            global_idx += line.chars().count() + 1; // +1 for '\n'
        }

        self.cursor = global_idx.min(self.text.chars().count());
    }

    /// 将光标移到指定位置：shift=true 时以当前锚点扩展选区，否则清除选区
    fn set_cursor_pos(&mut self, new_cursor: usize, shift: bool) {
        let len = self.text.chars().count();
        let new_cursor = new_cursor.min(len);
        if shift {
            let anchor = self.selection_start.unwrap_or(self.cursor);
            self.cursor = new_cursor;
            self.selection_start = Some(anchor);
            self.selection_end = Some(new_cursor);
        } else {
            self.cursor = new_cursor;
            self.selection_start = None;
            self.selection_end = None;
        }
    }

    pub fn move_cursor_left(&mut self, shift: bool) {
        self.set_cursor_pos(self.cursor.saturating_sub(1), shift);
    }

    pub fn move_cursor_right(&mut self, shift: bool) {
        self.set_cursor_pos(self.cursor + 1, shift);
    }

    pub fn move_cursor_up(&mut self, shift: bool) {
        // 优先按【可视行】导航：长逻辑行被软换行成多行时，Up 能逐可视行上移。
        // cached_rows 每帧渲染刷新；若尚未就绪（空）则回退到逻辑行导航。
        let rows = self.cached_rows.borrow().clone();
        if let Some(idx) = rows.iter().position(|&(s, e)| self.cursor >= s && self.cursor <= e) {
            let (s, _) = rows[idx];
            let col = self.cursor.saturating_sub(s);
            if idx > 0 {
                let (ps, pe) = rows[idx - 1];
                self.set_cursor_pos(ps + col.min(pe.saturating_sub(ps)), shift);
            } else {
                self.set_cursor_pos(0, shift);
            }
            return;
        }
        if !rows.is_empty() {
            // 有缓存但光标未命中（异常）：移到文首
            self.set_cursor_pos(0, shift);
            return;
        }
        // 回退：按逻辑行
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
            self.set_cursor_pos(new_idx, shift);
        }
    }

    pub fn move_cursor_down(&mut self, shift: bool) {
        // 见 move_cursor_up：优先按可视行导航，缓存未就绪时回退逻辑行。
        let rows = self.cached_rows.borrow().clone();
        if let Some(idx) = rows.iter().position(|&(s, e)| self.cursor >= s && self.cursor <= e) {
            let (s, _) = rows[idx];
            let col = self.cursor.saturating_sub(s);
            if idx + 1 < rows.len() {
                let (ns, ne) = rows[idx + 1];
                self.set_cursor_pos(ns + col.min(ne.saturating_sub(ns)), shift);
            } else {
                let len = self.text.chars().count();
                self.set_cursor_pos(len, shift);
            }
            return;
        }
        if !rows.is_empty() {
            let len = self.text.chars().count();
            self.set_cursor_pos(len, shift);
            return;
        }
        // 回退：按逻辑行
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
            self.set_cursor_pos(new_idx, shift);
        }
    }

    pub fn move_cursor_home(&mut self, shift: bool) {
        let (line, _) = self.cursor_line_col();
        let lines = self.get_lines();
        let mut idx = 0;
        for (i, l) in lines.iter().enumerate() {
            if i == line { break; }
            idx += l.chars().count() + 1;
        }
        self.set_cursor_pos(idx, shift);
    }

    pub fn move_cursor_end(&mut self, shift: bool) {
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
        self.set_cursor_pos(idx, shift);
    }

    /// 全选
    pub fn select_all(&mut self) {
        let len = self.text.chars().count();
        self.cursor = len;
        self.selection_start = Some(0);
        self.selection_end = Some(len);
    }

    /// 在光标处插入一段字符串（先删除现有选区），用于粘贴
    pub fn insert_str(&mut self, s: &str) {
        if self.is_readonly { return; }
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
        }
        let s = if let Some(max) = self.maxlength {
            let remaining = max.saturating_sub(self.text.chars().count());
            s.chars().take(remaining).collect::<String>()
        } else { s.to_string() };
        if s.is_empty() { return; }
        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.insert_str(byte_idx, &s);
        self.cursor += s.chars().count();
        self.mark_edited();
    }

    /// 粘贴文本
    pub fn paste(&mut self, s: &str) {
        self.insert_str(s);
    }

    /// 开始鼠标拖拽选择：定位光标并记录锚点
    pub fn start_drag_selection(&mut self, click_x: f32, click_y: f32, render: &dyn Render) {
        self.is_dragging = true;
        self.set_cursor_from_click(click_x, click_y, render);
        self.drag_start_cursor = self.cursor;
        self.selection_start = Some(self.cursor);
        self.selection_end = Some(self.cursor);
    }

    /// 拖拽过程中更新选区，返回选区是否发生变化
    pub fn update_drag_selection(&mut self, click_x: f32, click_y: f32, render: &dyn Render) -> bool {
        if !self.is_dragging {
            return false;
        }
        let old_selection_end = self.selection_end;
        self.set_cursor_from_click(click_x, click_y, render);
        let new_selection_end = Some(self.cursor);
        if old_selection_end != new_selection_end {
            self.selection_start = Some(self.drag_start_cursor);
            self.selection_end = new_selection_end;
            return true;
        }
        false
    }

    /// 结束拖拽选择，返回最终选中的文本（若有）
    pub fn end_drag_selection(&mut self) -> Option<String> {
        if !self.is_dragging {
            return None;
        }
        self.is_dragging = false;
        let selected = self.get_selected_text();
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end)
            && start == end {
                self.selection_start = None;
                self.selection_end = None;
                return None;
            }
        selected
    }

    /// 可视区高度（去除内边距与边框）
    fn visible_height(&self) -> f32 {
        let border_w = self.border_width.unwrap_or(1.0);
        self.height - self.padding_top - self.padding_bottom - 2.0 * border_w
    }

    /// 计算滚动条几何：返回 (x, 宽度, 轨道顶部, 轨道高, 滑块高, 滑块顶部)；无需滚动时 None
    fn scrollbar_geom(&self, render: &dyn Render) -> Option<(f32, f32, f32, f32, f32, f32)> {
        let content_h = self.content_height(render);
        // 文本视口（扣除上下 padding）决定是否需要滚动及滑块比例；轨道行程覆盖整个内框
        let visible_h = self.visible_height();
        if content_h <= visible_h {
            return None;
        }
        let scrollbar_w = 6.0;
        let border_w = self.border_width.unwrap_or(1.0);
        let x = self.x + self.width - scrollbar_w - border_w;
        let track_top = self.y + border_w;
        let track_h = self.height - 2.0 * border_w;
        let thumb_h = (visible_h / content_h * track_h).max(20.0);
        let max_scroll = content_h - visible_h;
        let thumb_y = track_top + if max_scroll > 0.0 { self.scroll_y / max_scroll * (track_h - thumb_h) } else { 0.0 };
        Some((x, scrollbar_w, track_top, track_h, thumb_h, thumb_y))
    }

    /// 点击是否落在滚动条滑块上
    pub fn scrollbar_thumb_hit(&self, x: f32, y: f32, render: &dyn Render) -> bool {
        if let Some((sx, sw, _tt, _th, thumb_h, ty)) = self.scrollbar_geom(render) {
            x >= sx - 3.0 && x <= sx + sw + 3.0 && y >= ty && y <= ty + thumb_h
        } else {
            false
        }
    }

    /// 开始拖拽滚动条滑块
    pub fn begin_scrollbar_drag(&mut self, y: f32, render: &dyn Render) {
        if let Some((_, _, _, _, _, thumb_y)) = self.scrollbar_geom(render) {
            // 拖拽为 1:1 直接落位：取消动画，防安卓触屏合成滚轮喂入的动画与拖拽叠加 2 倍速
            self.y_anim.get_mut().cancel();
            self.is_scrollbar_dragging = true;
            self.scrollbar_drag_offset = y - thumb_y;
        }
    }

    /// 拖拽滚动条滑块更新 scroll_y
    pub fn scroll_from_drag(&mut self, y: f32, render: &dyn Render) {
        if let Some((_x, _w, track_top, track_h, thumb_h, _ty)) = self.scrollbar_geom(render) {
            // 与 scrollbar_geom 的正向映射保持一致：滚动范围按文本视口（content_h - visible_h），
            // 滑块行程按整框轨道（track_h - thumb_h）；切勿用 track_h 当作可视高度。
            let max_scroll = (self.content_height(render) - self.visible_height()).max(0.0);
            let denom = (track_h - thumb_h).max(1.0);
            let ratio = ((y - track_top - self.scrollbar_drag_offset) / denom).clamp(0.0, 1.0);
            self.scroll_y = ratio * max_scroll;
            // 拖拽直接落位：幂等取消动画（防拖拽中途新滑轮喂入动画后与拖拽互相拉扯）
            self.y_anim.get_mut().cancel();
        }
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

    /// 集中处理 TextArea 的键盘事件（含修饰键），返回是否已处理（需重绘）
    pub fn handle_key(&mut self, key: &str, mods: KeyMods) -> bool {
        let shift = mods.shift;
        match key {
            "ArrowLeft" => { self.move_cursor_left(shift); true }
            "ArrowRight" => { self.move_cursor_right(shift); true }
            "ArrowUp" => { self.move_cursor_up(shift); true }
            "ArrowDown" => { self.move_cursor_down(shift); true }
            "Home" => { self.move_cursor_home(shift); true }
            "End" => { self.move_cursor_end(shift); true }
            "Backspace" => { if self.is_readonly { false } else { self.backspace(); true } }
            "Delete" => { if self.is_readonly { false } else { self.delete(); true } }
            "Enter" => { if self.is_readonly { false } else { self.insert_newline(); true } }
            "Ctrl+a" => { self.select_all(); true }
            "Ctrl+c" => {
                if let Some(t) = self.get_selected_text() { crate::platform::clipboard_put(&t); }
                true
            }
            "Ctrl+x" => {
                if self.is_readonly { return false; }
                if let Some(t) = self.get_selected_text() {
                    crate::platform::clipboard_put(&t);
                    self.delete_selection();
                    true
                } else {
                    false
                }
            }
            "Ctrl+v" => {
                if self.is_readonly { return false; }
                // Web：浏览器剪贴板读取只能是 Promise，发起异步请求并标记 pending，
                // 结果经主循环回投到 [`TextArea::apply_paste_result`]。
                #[cfg(target_arch = "wasm32")]
                {
                    if crate::platform::clipboard_needs_async_paste() {
                        crate::platform::request_paste();
                        self.paste_pending = true;
                        return true;
                    }
                }
                if let Some(t) = crate::platform::clipboard_get() {
                    let t = t.replace("\r\n", "\n").replace('\r', "\n");
                    self.insert_str(&t);
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    /// 应用异步粘贴回投结果（仅 `paste_pending` 状态生效）：有选区先替换选区，
    /// 无选区在光标处插入。返回是否发生插入（需重绘）。
    pub fn apply_paste_result(&mut self, text: Option<String>) -> bool {
        if !self.paste_pending {
            return false;
        }
        self.paste_pending = false;
        if self.is_readonly {
            return false;
        }
        match text {
            Some(t) => {
                let t = t.replace("\r\n", "\n").replace('\r', "\n");
                self.insert_str(&t);
                true
            }
            None => false,
        }
    }

    /// 判断坐标是否落在右下角 14x14 三角形 resize grip 区域
    pub fn resize_grip_hit(&self, x: f32, y: f32) -> bool {
        if !self.resize { return false; }
        let gx = self.x + self.width - 14.0;
        let gy = self.y + self.height - 14.0;
        // 三角形区域：x >= gx && y >= gy && (x - gx) + (y - gy) >= 14 (在斜边下方)
        if x >= gx && y >= gy {
            let dx = x - gx;
            let dy = y - gy;
            dx + dy >= 7.0 // 宽松判定，不必严格在三角形内
        } else {
            false
        }
    }

    /// 记录拖拽起始状态
    pub fn begin_resize(&mut self, mx: f32, my: f32) {
        self.is_resizing = true;
        self.resize_start_mx = mx;
        self.resize_start_my = my;
        self.resize_start_w = self.width;
        self.resize_start_h = self.height;
    }

    /// 计算新 width/height（最小 60x40）
    pub fn update_resize(&mut self, mx: f32, my: f32) {
        if !self.is_resizing { return; }
        let dw = mx - self.resize_start_mx;
        let dh = my - self.resize_start_my;
        self.width = (self.resize_start_w + dw).max(60.0);
        self.height = (self.resize_start_h + dh).max(40.0);
    }

    /// 复位 resize 拖拽状态
    pub fn end_resize(&mut self) {
        self.is_resizing = false;
    }

    /// 汇入一次滚轮滚动输入（step_down 正值 = 向下，scroll_y 增大）。默认汇入渐进/惯性
    /// 动画追及；无纵向溢出（未出现滚动条）时返回 false 留给外层滚动容器继续外抛。
    /// 两开关均关时回到旧的即时落位语义（零回归）。
    pub fn handle_wheel_scroll(&mut self, step_down: f32) -> bool {
        // 上界用渲染缓存的 max_scroll_cache：只钳下界会让未溢出内容被无限推大 scroll_y（文字消失）
        let max = self.max_scroll_cache.get();
        if max <= 0.0 || step_down.abs() < 0.01 {
            return false;
        }
        if !self.smooth_enabled && !self.inertia_enabled {
            let old = self.scroll_y;
            self.scroll_y = (self.scroll_y + step_down).clamp(0.0, max);
            return (self.scroll_y - old).abs() > 0.01;
        }
        let mut a = self.y_anim.get();
        let snap = a.feed(self.scroll_y, max, step_down, self.smooth_enabled, self.inertia_enabled);
        self.y_anim.set(a);
        if snap {
            self.scroll_y = a.target;
        }
        // 真落位变化或「目标已偏离当前位（动画待追及）」都视为已消费，需重绘
        snap || (a.target - self.scroll_y).abs() > 0.01
    }

    /// 每帧推进滚动动画（由 registry 顶层驱动 / 宿主 ScrollView 递归调用）。
    /// 返回 true 表示本帧有推进（需重绘），false 表示空闲（不产生空转重绘）。
    pub fn advance_scroll_anim(&mut self) -> bool {
        let mut a = self.y_anim.get();
        if let Some(val) = a.step(self.scroll_y, self.max_scroll_cache.get(), self.smooth_enabled, self.inertia_enabled) {
            self.scroll_y = val;
            self.y_anim.set(a);
            return true;
        }
        false
    }

    /// 是否有滚动动画在跑（供 has_animation 判定是否需保持 LoadingTick 逐帧驱动）。
    pub fn scroll_anim_active(&self) -> bool {
        self.y_anim.get().is_active()
    }
}

// 剪贴板读写已收敛到 [`crate::platform`]（桌面内建 arboard 默认实现，
// Web/Android 由各自平台 backend 注入），组件不再直接依赖 arboard。

/// 重建时只搬编辑态；布局、拖拽与渲染缓存由新树重新计算。
struct TextAreaRuntimeState {
    text: Option<String>,
    cursor: usize,
    selection: (Option<usize>, Option<usize>),
    scroll_y: f32,
    focused: bool,
    text_on_focus: String,
    ime_preedit: Option<String>,
    editing: bool,
}

impl Widget for TextArea {
    fn runtime_state_snapshot(&self, bound_attrs: &[String]) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        let text_bound = bound_attrs.iter().any(|a| matches!(a.as_str(), "text" | "value"));
        Some(Box::new(TextAreaRuntimeState {
            text: (!text_bound).then(|| self.text.clone()),
            cursor: self.cursor,
            selection: (self.selection_start, self.selection_end),
            scroll_y: self.scroll_y,
            focused: self.is_focused,
            text_on_focus: self.text_on_focus.clone(),
            ime_preedit: self.ime_preedit.clone(),
            editing: self.editing,
        }))
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        let Ok(st) = state.downcast::<TextAreaRuntimeState>() else { return };
        if let Some(text) = st.text { self.text = text; }
        let len = self.text.chars().count();
        self.cursor = st.cursor.min(len);
        self.selection_start = st.selection.0.map(|v| v.min(len));
        self.selection_end = st.selection.1.map(|v| v.min(len));
        // 首次渲染尚无 max_scroll_cache，不用旧布局的上界裁掉有效滚动位置。
        self.scroll_y = st.scroll_y.max(0.0);
        self.auto_scroll_cursor = self.cursor;
        self.is_focused = st.focused;
        self.text_on_focus = st.text_on_focus;
        self.ime_preedit = st.ime_preedit;
        self.editing = st.focused && st.editing;
        self.cursor_visible.set(st.focused);
        self.cursor_blink_counter.set(0);
    }
    // =====  文字选区拖拽：TextArea 兼作「选区源 + 文本落点」，零 @drop 代码即得搬运/复制 =====

    /// 仅当按下落在非空选区内时才是拖拽源（携带选区文本）；否则返回 `None`，由原生「按下拖动扩展选区」接管。
    fn hit_drag_item(&self, x: f32, y: f32) -> Option<(usize, String, (f32, f32, f32, f32))> {
        if !self.has_nonempty_selection() {
            return None;
        }
        let rect = self.selection_screen_rect()?;
        if !(x >= rect.0 && x <= rect.0 + rect.2 && y >= rect.1 && y <= rect.1 + rect.3) {
            return None;
        }
        let text = self.get_selected_text()?;
        let anchor = self.selection_start.unwrap_or(0);
        Some((anchor, text, rect))
    }

    fn drag_item_any(&self, _index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.get_selected_text().map(|s| Box::new(s) as Box<dyn std::any::Any + Send + Sync>)
    }

    /// 落点插入位：把 `(x,y)` 用缓存像素布局反算成光标 char 索引；落在组件框外或缓存未就绪则 `None`。
    fn drop_index_at(&self, x: f32, y: f32) -> Option<usize> {
        let (wx, wy) = self.get_position();
        let (ww, wh) = self.get_size();
        if x < wx || x > wx + ww || y < wy || y > wy + wh {
            return None;
        }
        self.caret_at_cached(x, y)
    }

    /// 插入指示线：落点光标处一条 2px 竖线（组件绝对坐标）。
    fn drag_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let (cx, cy, ch) = self.caret_screen(index)?;
        Some((cx - 1.0, cy, 2.0, ch))
    }

    /// 边缘自动滚动：拖拽悬停上/下缘时按一个可视行步进滚动。
    fn drag_edge_scroll(&mut self, x: f32, y: f32) -> bool {
        let (wx, wy) = self.get_position();
        let (ww, wh) = self.get_size();
        if x < wx || x > wx + ww || y < wy || y > wy + wh {
            return false;
        }
        let edge = 24.0;
        let line_h = self.font_size * self.line_height;
        let before = self.scroll_y;
        self.y_anim.get_mut().cancel();
        if y < wy + edge {
            self.scroll_y = (self.scroll_y - line_h).max(0.0);
        } else if y > wy + wh - edge {
            let max = self.max_scroll_cache.get();
            self.scroll_y = (self.scroll_y + line_h).min(max);
        } else {
            return false;
        }
        (self.scroll_y - before).abs() > 0.01
    }

    fn dnd_requires_item_source(&self) -> bool {
        true
    }

    fn dnd_accepts_text(&self) -> bool {
        true
    }

    /// 同源移动：把当前选区文本搬到落点光标处（删原选区 → 插到新位）。落点落在选区内/紧贴视为不动。
    fn dnd_auto_drop(&mut self, _src_index: Option<usize>, x: f32, y: f32) -> DndAuto {
        if self.is_readonly {
            return DndAuto::Ignored;
        }
        let Some(text) = self.get_selected_text() else {
            return DndAuto::Ignored;
        };
        let Some(caret) = self.caret_at_cached(x, y) else {
            return DndAuto::Ignored;
        };
        let (s, e) = match (self.selection_start, self.selection_end) {
            (Some(a), Some(b)) if a != b => (a.min(b), a.max(b)),
            _ => return DndAuto::Ignored,
        };
        // 落点在选区内部或紧贴边界 → 自我移动无意义，交应用侧 @drop（不接管）。
        if caret >= s && caret <= e {
            return DndAuto::Ignored;
        }
        let sel_len = e - s;
        self.delete_selection(); // 光标停在 s，选区清空
        // 删除使 s 之后的索引整体前移 sel_len，据此校正落点。
        let new_caret = if caret > e { caret - sel_len } else { caret };
        self.cursor = new_caret.min(self.text.chars().count());
        self.insert_str(&text);
        DndAuto::Restructured
    }

    /// 跨控件复制：在落点光标处插入拖来的文字（若有选区先替换）。
    fn dnd_insert_text(&mut self, text: &str, x: f32, y: f32) -> bool {
        if self.is_readonly || text.is_empty() {
            return false;
        }
        let Some(caret) = self.caret_at_cached(x, y) else {
            return false;
        };
        self.clear_selection();
        self.cursor = caret.min(self.text.chars().count());
        self.insert_str(text);
        true
    }

    ///  残余：文字拖拽落地后交回全文快照，总线据此补发 `@input`（与逐键输入同一条绑定链路）。
    fn dnd_text_snapshot(&self) -> Option<String> {
        Some(self.text.clone())
    }

    fn render(&self, render: &mut dyn Render) {
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;

        if !self.visible { return; }

        let theme = crate::theme::get_theme();
        let actual_border_width = self.border_width.unwrap_or(1.0);

        // 背景
        let bg_style: ColorStyle = match &self.background_color {
            Some(ColorStyle::Color(c)) => ColorStyle::Color(Color::rgba(c.red, c.green, c.blue, self.opacity)),
            Some(other) => other.clone(),
            None => ColorStyle::Color(Color::rgba(theme.input_bg_normal.red, theme.input_bg_normal.green, theme.input_bg_normal.blue, self.opacity)),
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if actual_border_width > 0.0 {
            let state_border = if self.is_focused {
                theme.input_border_focused
            } else if self.is_hovered {
                theme.input_border_hover
            } else {
                theme.input_border_normal
            };
            let border_style: ColorStyle = crate::ui::gradient_util::resolve_paint(self.border_color.as_ref(), state_border);

            if radius > 0.0 {
                let outer_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let outer_rect = Rectangle::new_with_radius(
                    self.x as i32, self.y as i32,
                    self.width as i32, self.height as i32,
                    outer_radius,
                );
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(border_style.clone()));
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
                        .fill_attr(FillAttr::new().color_style(bg_style.clone()));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }
            } else {
                let outer_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(border_style.clone()));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = self.x + actual_border_width;
                let inner_y = self.y + actual_border_width;
                let inner_w = self.width - 2.0 * actual_border_width;
                let inner_h = self.height - 2.0 * actual_border_width;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32);
                    let inner_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(bg_style.clone()));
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
                render.draw_shape(Shape::Rectangle(ShapeAttr(rounded_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style.clone())))));
            } else {
                let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style.clone())))));
            }
        }

        // 裁剪区域
        let clip_rect = Rect::new(
            self.x + actual_border_width,
            self.y + actual_border_width,
            self.width - 2.0 * actual_border_width,
            self.height - 2.0 * actual_border_width,
        );
        // 文本可视裁剪区：在内框基础上再扣除上下左右 padding，使文字/选区/光标不会画进 padding 区
        // （滚动时贴边被裁），修复「字会越界」。滚动条仍用 clip_rect（跨整个内框高度）。
        let text_clip = Rect::new(
            self.x + actual_border_width + self.padding_left,
            self.y + actual_border_width + self.padding_top,
            (self.width - 2.0 * actual_border_width - self.padding_left - self.padding_right).max(0.0),
            (self.height - 2.0 * actual_border_width - self.padding_top - self.padding_bottom).max(0.0),
        );

        let line_h = self.font_size * self.line_height;
        let text_x = self.x + self.padding_left + actual_border_width;
        // 渲染侧再钳一次 scroll_y：任何来源（外部 set_attr / 历史哨兵 / 布局未及时 clamp）
        // 的越界值都不得把文字整体推出裁剪区造成「空白控件」。
        let content_h_render = self.content_height(render);
        let visible_h_render = self.height - self.padding_top - self.padding_bottom - 2.0 * actual_border_width;
        let max_scroll_render = (content_h_render - visible_h_render).max(0.0);
        self.max_scroll_cache.set(max_scroll_render);
        let scroll_y_render = self.scroll_y.clamp(0.0, max_scroll_render);
        let text_start_y = self.y + self.padding_top + actual_border_width - scroll_y_render;

        // 缓存本次渲染的可视行区间，供上下方向键按可视行导航（handle_key 无 render 可用）。
        *self.cached_rows.borrow_mut() = self.compute_row_ranges(render);
        // 同步缓存逐可视行像素布局，供拖拽总线在无 render 时反算光标/选区包围盒。
        *self.cached_layout.borrow_mut() = self.compute_pixel_layout(render);

        // 渲染选中文本高亮
        // 必须按【软换行后的可视行】逐行计算，与下方文本渲染(get_wrapped_lines)使用同一套行划分。
        // 旧实现按逻辑行(get_lines)绘制单个矩形：当一个逻辑行被软换行成多个可视行时，只在首行画一条
        // 以整段文本宽度绘制、再被裁剪填满首行的矩形，续行完全得不到高亮 → 表现为"多行选区最后一行未被选中"。
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end { (start, end) } else { (end, start) };
            if min < max {
                let border_w = self.border_width.unwrap_or(1.0);
                let wrap_avail_w = self.width - self.padding_left - self.padding_right - 2.0 * border_w;
                let lines = self.get_lines();
                let mut global_offset = 0usize; // 当前逻辑行首字符的全局 char 索引
                let mut wrapped_idx = 0usize;   // 当前可视行（换行后）索引
                for line in &lines {
                    let line_len = line.chars().count();
                    let line_start = global_offset;
                    let line_end = global_offset + line_len; // 不含换行符

                    let need_wrap = self.wrap && wrap_avail_w > 0.0 && line_len > 0
                        && render.get_text_width(line, self.font_size) > wrap_avail_w;

                    if !need_wrap {
                        // 整个逻辑行仅占一个可视行
                        self.draw_selection_segment(render, &text_clip, line, line_start, min, max, wrapped_idx, text_x, text_start_y, line_h);
                        wrapped_idx += 1;
                    } else {
                        // 该逻辑行被软换行成多个可视行：二分复算与 get_wrapped_lines 一致的切分点
                        let chars: Vec<char> = line.chars().collect();
                        let mut start_c = 0usize;
                        while start_c < chars.len() {
                            let mut end_c = chars.len();
                            let mut lo = start_c + 1;
                            let mut hi = chars.len();
                            while lo <= hi {
                                let mid = (lo + hi) / 2;
                                let sub: String = chars[start_c..mid].iter().collect();
                                let w = render.get_text_width(&sub, self.font_size);
                                if w <= wrap_avail_w {
                                    lo = mid + 1;
                                    end_c = mid;
                                } else {
                                    hi = mid - 1;
                                }
                            }
                            if end_c <= start_c {
                                end_c = start_c + 1;
                            }
                            let end_c = end_c.min(chars.len());
                            let row_text: String = chars[start_c..end_c].iter().collect();
                            let row_global_start = line_start + start_c;
                            self.draw_selection_segment(render, &text_clip, &row_text, row_global_start, min, max, wrapped_idx, text_x, text_start_y, line_h);
                            wrapped_idx += 1;
                            start_c = end_c;
                        }
                    }
                    global_offset = line_end + 1; // +1 for '\n'
                }
            }
        }

        // 渲染文本行（使用自动换行）
        let wrapped_lines = self.get_wrapped_lines(render);

        if self.text.is_empty() && self.ime_preedit.is_none() {
            // 占位符
            let placeholder_y = text_start_y;
            let font = Font::new(self.font_family.clone(), self.font_size);
            let mut text = Text::new(text_x as i32, placeholder_y as i32, self.placeholder.clone());
            text.font = font;
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.placeholder_color)))
                .clip_mask(text_clip.clone());
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        } else {
            let font = Font::new(self.font_family.clone(), self.font_size);
            for (line_idx, (line_text, _is_soft_wrap)) in wrapped_lines.iter().enumerate() {
                if line_text.is_empty() && self.ime_preedit.is_none() { continue; }
                let line_y = text_start_y + line_idx as f32 * line_h;
                // 跳过不可见行
                if line_y + line_h < self.y + actual_border_width { continue; }
                if line_y > self.y + self.height - actual_border_width { break; }

                let mut display_text = line_text.clone();
                // IME预编辑文本显示在光标行
                if let Some(ref preedit) = self.ime_preedit {
                    let cursor_wrapped = self.cursor_wrapped_line(render);
                    if line_idx == cursor_wrapped {
                        display_text.push_str(preedit);
                    }
                }

                let mut text_obj = Text::new(text_x as i32, line_y as i32, display_text);
                text_obj.font = font.clone();
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.foreground_color)))
                    .clip_mask(text_clip.clone());
                render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
            }
        }

        // 渲染光标（使用自动换行后的行位置）
        if self.is_focused {
            let (logical_line, col) = self.cursor_line_col();
            let lines = self.get_lines();
            let line_text = lines.get(logical_line).unwrap_or(&"");

            // 计算光标在换行后的行索引和该行内的 x 偏移
            let border_w = self.border_width.unwrap_or(1.0);
            let text_width = self.width - self.padding_left - self.padding_right - 2.0 * border_w;
            let mut cursor_wrapped_line = 0;
            let mut cursor_x_offset = 0.0;

            if self.wrap && text_width > 0.0 {
                let line_full_width = render.get_text_width(line_text, self.font_size);
                if line_full_width > text_width && !line_text.is_empty() {
                    // 该逻辑行有换行，找到光标所在的子行
                    let chars: Vec<char> = line_text.chars().collect();
                    let mut start = 0;
                    while start < chars.len() {
                        let mut end = chars.len();
                        let mut lo = start + 1;
                        let mut hi = chars.len();
                        while lo <= hi {
                            let mid = (lo + hi) / 2;
                            let sub: String = chars[start..mid].iter().collect();
                            let w = render.get_text_width(&sub, self.font_size);
                            if w <= text_width {
                                lo = mid + 1;
                                end = mid;
                            } else {
                                hi = mid - 1;
                            }
                        }
                        if end <= start { end = start + 1; }
                        let end = end.min(chars.len());

                        if col >= start && col <= end {
                            // 光标在这个子行
                            let text_before: String = chars[start..col].iter().collect();
                            cursor_x_offset = render.get_text_width(&text_before, self.font_size);
                            break;
                        }
                        if col > end {
                            cursor_wrapped_line += 1;
                            start = end;
                        } else {
                            break;
                        }
                    }
                } else {
                    // 该逻辑行只有一行
                    let text_before: String = line_text.chars().take(col).collect();
                    cursor_x_offset = render.get_text_width(&text_before, self.font_size);
                }
            } else {
                let text_before: String = line_text.chars().take(col).collect();
                cursor_x_offset = render.get_text_width(&text_before, self.font_size);
            }

            // 计算光标所在逻辑行之前的所有换行行数
            let mut wrapped_line_offset = 0;
            for (i, line) in lines.iter().enumerate() {
                if i >= logical_line { break; }
                if self.wrap && text_width > 0.0 && !line.is_empty() {
                    let lw = render.get_text_width(line, self.font_size);
                    if lw > text_width {
                        let chars: Vec<char> = line.chars().collect();
                        let mut start = 0;
                        while start < chars.len() {
                            let mut end = chars.len();
                            let mut lo = start + 1;
                            let mut hi = chars.len();
                            while lo <= hi {
                                let mid = (lo + hi) / 2;
                                let sub: String = chars[start..mid].iter().collect();
                                let w = render.get_text_width(&sub, self.font_size);
                                if w <= text_width { lo = mid + 1; end = mid; }
                                else { hi = mid - 1; }
                            }
                            if end <= start { end = start + 1; }
                            start = end.min(chars.len());
                            wrapped_line_offset += 1;
                        }
                    } else {
                        wrapped_line_offset += 1;
                    }
                } else {
                    wrapped_line_offset += 1;
                }
            }

            let cursor_y = text_start_y + (wrapped_line_offset + cursor_wrapped_line) as f32 * line_h;
            let cursor_x = text_x + cursor_x_offset;

            let color = if self.is_focused && self.cursor_visible.get() {
                self.cursor_color
            } else {
                self.background_color.as_ref().map(|cs| cs.unwrap_or_color(theme.input_bg_normal)).unwrap_or(theme.input_bg_normal)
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
                clip_mask: Some(text_clip.clone()),
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(cursor_rect, cursor_draw_attr)));
        }

        // 滚动条（在裁剪区域内绘制，避免超出可视区域）
        // 轨道覆盖整个内框高度（border 到 border），仅滚动范围/滑块比例按文本视口（扣除上下 padding）计算
        let content_h = content_h_render;
        let visible_h = visible_h_render;
        if content_h > visible_h {
            let scrollbar_w = 6.0;
            let scrollbar_x = self.x + self.width - scrollbar_w - actual_border_width;
            let track_top = self.y + actual_border_width;
            let track_h = self.height - 2.0 * actual_border_width;
            let thumb_h = (visible_h / content_h * track_h).max(20.0);
            let max_scroll = max_scroll_render;
            let thumb_y = track_top + if max_scroll > 0.0 { scroll_y_render / max_scroll * (track_h - thumb_h) } else { 0.0 };

            // 轨道（极淡底色）
            let track_rect = Rectangle::new(scrollbar_x as i32, track_top as i32, scrollbar_w as i32, track_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect,
                DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(0, 0, 0, 20))))
                    .clip_mask(clip_rect.clone()))));

            // 滑块（圆角、半透明深灰）
            use huiyu_gui_ui::style::radius::Radius as _Radius;
            use huiyu_gui_ui::style::unit::Unit as _Unit;
            let thumb_radius = _Radius::new_with_same(_Unit::Px(3));
            let thumb_rect = Rectangle::new_with_radius(
                scrollbar_x as i32, thumb_y.round() as i32, scrollbar_w as i32, thumb_h.round() as i32, thumb_radius);
            render.draw_shape(Shape::Rectangle(ShapeAttr(thumb_rect,
                DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(60, 60, 70, 140))))
                    .clip_mask(clip_rect))));
        }

        // Resize grip（右下角三条短斜线，14x14 区域）
        if self.resize {
            let grip_size = 14.0;
            let gx = self.x + self.width - grip_size - actual_border_width;
            let gy = self.y + self.height - grip_size - actual_border_width;
            let grip_color = if self.is_focused {
                theme.input_border_focused
            } else {
                Color::rgba(120, 120, 130, 160)
            };
            // 画三条 45° 短斜线（从右下到左上的方向）
            for i in 0..3u32 {
                let offset = (i as f32 + 1.0) * 4.0;
                let x1 = gx + grip_size - offset;
                let y1 = gy + grip_size;
                let x2 = gx + grip_size;
                let y2 = gy + grip_size - offset;
                let line_rect_w = 1;
                // 用极小矩形模拟线段（渲染引擎没有画线时使用矩形）
                let steps = 6;
                for s in 0..steps {
                    let t = s as f32 / (steps - 1) as f32;
                    let px = x1 + (x2 - x1) * t;
                    let py = y1 + (y2 - y1) * t;
                    let dot = Rectangle::new(px as i32, py as i32, line_rect_w, line_rect_w);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(dot,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(grip_color))))));
                }
            }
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // text/value 需特殊处理：反转义 `\n` 并把光标移到末尾（与用户输入一致），不走字段宏。
        match attr_name {
            // DSL 构建期以 `value:` 书写初值，`{{}}` 动态绑定推送亦走 "value"，与 "text" 同义
            "text" | "value" => {
                let raw = value.replace("\\n", "\n");
                // 与 [`Input::set_attr`] 同口径：焦点内且自上次推入后又改过文本
                // ⇒ **绑定重放**不得把模型值盖回框里。护栏恒开（原 `HYGUI_INPUT_EDIT_GUARD`
                // 环境变量已固化删除），且只在 `{{}}` 重放作用域内生效，DSL 构建期
                // 初值与应用侧显式 `set_widget_attr` 一律照旧落笔。
                if crate::ui::widget_factory::should_guard_text_edit(self.is_editing()) {
                    tracing::debug!(
                        "TextArea#{}：跳过绑定重放对 text 的覆盖（模型值={value:?}，框内={:?}）——\
                         焦点内且用户正在编辑",
                        self.id,
                        self.text
                    );
                    return;
                }
                let next = if let Some(max) = self.maxlength {
                    raw.chars().take(max).collect::<String>()
                } else { raw };
                let changed = next != self.text;
                self.text = next;
                self.cursor = self.text.chars().count();
                // 文本整体换了，旧选区字节下标已失效；清空以免渲染/复制越界。
                // 日志类只读框靠绑定重放持续追加，清选区等价于「有新输出时放弃框选」，
                // 配合应用层「滚动锁定」即可在锁定态稳定框选复制。
                if changed {
                    self.selection_start = None;
                    self.selection_end = None;
                    self.is_dragging = false;
                }
                // `scroll-on-set: end|caret` 同样对**绑定重放**生效：运行控制台等持续追加的
                // 只读框靠它稳定贴底，避免外层 ScrollView 反复重排造成的刷新抖动。
                // 仅在文本确实变化时滚动，避免每帧无谓标脏。
                if changed {
                    match self.scroll_on_set.as_str() {
                        "end" => self.scroll_to_end(),
                        "caret" => self.scroll_to_cursor(),
                        _ => {}
                    }
                }
                // 这次推入**被接受** ⇒ 框内内容与模型重新一致，编辑闩复位。
                self.editing = false;
                return;
            }
            _ => {}
        }
        // 其余可解析字段（placeholder/color/background-color/border-color/font-size/readonly 等）
        // 交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m41_rebuild_keeps_editor_state_and_empty_text() {
        let mut old = TextArea::new();
        old.text = "中文abc".into();
        old.cursor = 3;
        old.selection_start = Some(1);
        old.selection_end = Some(4);
        old.scroll_y = 42.0;
        old.set_focused(true);
        old.editing = true;
        old.ime_preedit = Some("拼".into());
        let mut fresh = TextArea::new();
        fresh.restore_runtime_state(old.runtime_state_snapshot(&[]).unwrap());
        assert_eq!((&fresh.text, fresh.cursor, fresh.selection_start, fresh.selection_end), (&old.text, 3, Some(1), Some(4)));
        assert_eq!(fresh.scroll_y, 42.0);
        assert!(fresh.is_focused && fresh.editing && fresh.cursor_visible.get());
        assert_eq!(fresh.ime_preedit.as_deref(), Some("拼"));
        old.text.clear();
        fresh.restore_runtime_state(old.runtime_state_snapshot(&[]).unwrap());
        assert!(fresh.text.is_empty());
        assert_eq!(fresh.cursor, 0);
    }

    #[test]
    fn m41_bound_text_wins_and_indices_are_clamped() {
        for attr in ["text", "value"] {
            let mut old = TextArea::new();
            old.set_text("旧内容较长");
            old.selection_start = Some(2);
            old.selection_end = Some(6);
            let mut fresh = TextArea::new();
            fresh.set_attr(attr, "新");
            fresh.restore_runtime_state(old.runtime_state_snapshot(&[attr.into()]).unwrap());
            assert_eq!(fresh.text, "新");
            assert_eq!((fresh.cursor, fresh.selection_start, fresh.selection_end), (1, Some(1), Some(1)));
        }
    }
    use std::sync::{Arc, Mutex};
    use crate::component::widget::widget_trait::{WidgetPtr, WidgetRegistry};
    use crate::event::EventType;

    /// 构造一个单可视行、可无 render 反算光标的 TextArea：行首屏幕 x = `x + 9`，第 j 个插入位屏幕 x = `x + 9 + j*char_w`。
    /// （padding 8 + border 1 = 9；缓存手播，绕过 `render` 测宽）
    fn line_ta(text: &str, x: f32, char_w: f32) -> TextArea {
        let mut ta = TextArea::new();
        ta.x = x;
        ta.y = 0.0;
        ta.width = 100.0;
        ta.height = 20.0;
        ta.padding_left = 8.0;
        ta.padding_right = 8.0;
        ta.padding_top = 8.0;
        ta.padding_bottom = 8.0;
        ta.border_width = None;
        ta.font_size = 10.0;
        ta.line_height = 1.0;
        ta.scroll_y = 0.0;
        ta.wrap = false;
        ta.text = text.to_string();
        ta.cursor = 0;
        let n = text.chars().count();
        let char_x: Vec<f32> = (0..=n).map(|j| j as f32 * char_w).collect();
        ta.cached_layout = RefCell::new(vec![CachedTextRow { global_start: 0, char_x }]);
        ta
    }

    /// 命中：仅当按下落在非空选区内才报拖拽源，区外/无选区均不报。
    #[test]
    fn hit_drag_item_only_inside_selection() {
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4); // "bcd"，选区屏 x 范围 [19, 49]
        // 区内 (30,13) → 源，携选区文本
        let hit = Widget::hit_drag_item(&ta, 30.0, 13.0).expect("区内应按为选区源");
        assert_eq!(hit.1, "bcd");
        // 区外 (5,13) 与无选区均不报
        assert!(Widget::hit_drag_item(&ta, 5.0, 13.0).is_none());
        let ta2 = line_ta("abcde", 0.0, 10.0);
        assert!(Widget::hit_drag_item(&ta2, 30.0, 13.0).is_none());
    }

    /// 同源移动：选区 "bcd" 拖到首部→"bcdae"，拖到尾部→"aebcd"，删后索引前移量据此校正。
    #[test]
    fn same_widget_move_forward_and_backward() {
        // 拖到光标 0 之前（首部）
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        assert_eq!(ta.dnd_auto_drop(None, 9.0, 13.0), DndAuto::Restructured);
        assert_eq!(ta.text, "bcdae");
        assert!(ta.selection_start.is_none() && ta.selection_end.is_none(), "移动后应清选区");

        // 拖到末尾（光标 5）
        let mut tb = line_ta("abcde", 0.0, 10.0);
        tb.selection_start = Some(1);
        tb.selection_end = Some(4);
        assert_eq!(tb.dnd_auto_drop(None, 59.0, 13.0), DndAuto::Restructured);
        assert_eq!(tb.text, "aebcd");
    }

    /// 落点落在选区内部→自我移动无意义，不接管（交应用侧 `@drop`）。
    #[test]
    fn same_widget_drop_inside_selection_is_ignored() {
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        assert_eq!(ta.dnd_auto_drop(None, 29.0, 13.0), DndAuto::Ignored); // 光标 2 在 [1,4] 内
        assert_eq!(ta.text, "abcde", "不接管时文本不动");
    }

    /// 跨控件插入（复制）：在落点光标处插入拖来的文字，有选区先替换。
    #[test]
    fn cross_widget_insert_at_caret() {
        let mut ta = line_ta("XY", 200.0, 10.0); // 行首屏 x = 209
        assert!(ta.dnd_insert_text("bcd", 219.0, 13.0), "应插入并返回需重绘");
        assert_eq!(ta.text, "XbcdY");
        assert!(ta.dnd_accepts_text());
    }

    /// 只读保护：只读框既不同源移动也不同跨控件插入（不污染数据）。
    #[test]
    fn readonly_blocks_text_drag() {
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.is_readonly = true;
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        assert_eq!(ta.dnd_auto_drop(None, 9.0, 13.0), DndAuto::Ignored);
        assert!(!ta.dnd_insert_text("zz", 9.0, 13.0));
        assert_eq!(ta.text, "abcde");
    }

    /// 总线端到端·同源移动：只写 `draggable`（无 `drop-target`）也能拖选区到光标处就地搬运。
    #[test]
    fn bus_same_widget_drag_release_moves() {
        let mut reg = WidgetRegistry::new();
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        let ptr: WidgetPtr = Arc::new(Mutex::new(Box::new(ta) as Box<dyn Widget>));
        reg.insert(20, ptr.clone());
        reg.set_drag_caps(20, true, false);

        reg.drag_begin_at(30.0, 13.0); // 落在选区内
        assert_eq!(reg.drag_source(), Some(20));
        let _ = reg.drag_move_events(9.0, 13.0); // 越过阈值→激活
        let evs = reg.drag_release_events(9.0, 13.0);
        assert!(evs.iter().any(|e| e.event_type == EventType::Drop), "同源应发 Drop");
        // 残余：落地后总线按快照补发 `@input`（与逐键输入同一条绑定链路），且排在 Drop 之后。
        let drop_at = evs.iter().position(|e| e.event_type == EventType::Drop).unwrap();
        let input = evs.iter().find(|e| e.event_type == EventType::Input).expect("同源移动应补发 @input");
        assert!(
            evs.iter().position(|e| e.event_type == EventType::Input).unwrap() > drop_at,
            "@input 须排在 Drop 之后"
        );
        assert_eq!(input.widget_id, 20);
        assert_eq!(input.value.as_ref().and_then(|v| v.as_str()), Some("bcdae"), "@input 携拖拽后全文");

        assert_eq!(ptr.lock().unwrap().as_any().downcast_ref::<TextArea>().unwrap().text, "bcdae");
        assert!(reg.take_dnd_reorder().is_none(), "文字移动为 Restructured，不入模型回写队");
    }

    /// 总线端到端·跨控件复制：源 A 选区拖到目标 B（`drop-target`）→ B 插入、A 不变（复制语义）。
    #[test]
    fn bus_cross_widget_drag_release_copies() {
        let mut reg = WidgetRegistry::new();
        let mut a = line_ta("abcde", 0.0, 10.0);
        a.selection_start = Some(1);
        a.selection_end = Some(4);
        let pa: WidgetPtr = Arc::new(Mutex::new(Box::new(a) as Box<dyn Widget>));
        reg.insert(30, pa.clone());
        reg.set_drag_caps(30, true, false);

        let b = line_ta("XY", 200.0, 10.0);
        let pb: WidgetPtr = Arc::new(Mutex::new(Box::new(b) as Box<dyn Widget>));
        reg.insert(31, pb.clone());
        reg.set_drag_caps(31, false, true); // 仅为落点

        reg.drag_begin_at(30.0, 13.0);
        let _ = reg.drag_move_events(210.0, 13.0);
        let evs = reg.drag_release_events(219.0, 13.0); // 落在 B 光标 1
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("跨控件应发 Drop");
        assert_eq!(drop.widget_id, 31);
        // 残余：跨控件复制同样补发 `@input`，且挂**目标**控件 id。
        let input = evs.iter().find(|e| e.event_type == EventType::Input).expect("跨控件复制应补发 @input");
        assert_eq!(input.widget_id, 31);
        assert_eq!(input.value.as_ref().and_then(|v| v.as_str()), Some("XbcdY"));

        assert_eq!(pb.lock().unwrap().as_any().downcast_ref::<TextArea>().unwrap().text, "XbcdY", "目标应收到副本");
        assert_eq!(pa.lock().unwrap().as_any().downcast_ref::<TextArea>().unwrap().text, "abcde", "源不变（复制）");
    }

    // ===== ：焦点在别处时程序化改文本、无 render 的滚到末尾/光标 =====

    /// 现状钉住：未聚焦 + `scroll-on-set` 缺省 keep 时，`set_text` 把光标移到文末，但
    /// 既不动 `scroll_y` 也不动 `auto_scroll_cursor`（光标与视图可以矛盾，正是本缺口的根子）。
    #[test]
    fn set_text_keeps_view_when_unfocused_and_keep() {
        let mut ta = TextArea::new();
        ta.scroll_y = 30.0;
        assert_eq!(ta.scroll_on_set, "keep", "缺省应为 keep");
        ta.set_text("一\n二\n三\n四\n五\n六");
        assert_eq!(ta.cursor, 11, "set_text 应把光标移到文末（6 字符 + 5 换行）");
        assert_eq!(ta.scroll_y, 30.0, "未聚焦且 keep 时视图原地不动");
        assert_eq!(ta.auto_scroll_cursor, 0, "keep 不认领光标跟随基线");
    }

    /// 构造一个多行、可无 render 算滚动的 TextArea：wrap=false，每行 1 字，缓存手播。
    /// `max_scroll_cache` = 内容总高 - 可视高；`cached_layout` 每行一行首索引。
    fn multiline_ta(lines: usize) -> TextArea {
        let mut ta = TextArea::new();
        ta.font_size = 10.0;
        ta.line_height = 1.0;
        ta.height = 60.0; // visible_h = 60 - 8 - 8 - 2 = 42
        ta.padding_top = 8.0;
        ta.padding_bottom = 8.0;
        ta.border_width = None;
        ta.wrap = false;
        let text: String = (0..lines).map(|i| ((b'a' + i as u8) as char).to_string() + "\n").collect();
        let text = text.trim_end().to_string();
        ta.text = text.clone();
        // 每行一个可视行：行 k 首字符索引 = k*2（字符 + 换行），行内 1 字（char_x 长 2）
        let rows: Vec<CachedTextRow> = (0..lines)
            .map(|k| CachedTextRow { global_start: k * 2, char_x: vec![0.0, 6.0] })
            .collect();
        ta.cached_layout = RefCell::new(rows);
        ta.max_scroll_cache.set((lines as f32 * 10.0 - 42.0).max(0.0));
        ta
    }

    /// `scroll_to_end` 无 render：把一个越过上界的定值交给每帧 clamp，断言其钳到新底（等价于“到底”）。
    #[test]
    fn scroll_to_end_lands_at_bottom_without_render() {
        let mut ta = multiline_ta(6); // max_scroll_cache = 60 - 42 = 18
        ta.cursor = 0;
        ta.scroll_to_end();
        let max = ta.max_scroll_cache.get();
        assert!(ta.scroll_y >= max, "应越过上界，借下一帧 clamp(0,新max) 落到底");
        assert_eq!(ta.scroll_y.clamp(0.0, max), max, "钳位后即真正底部");
        assert_eq!(ta.auto_scroll_cursor, ta.cursor, "到底同时认领跟随基线，防下一帧拉回");
        assert_eq!(ta.scroll_y, max, "落底值必须有界，不得留 1e7 哨兵把文字推出裁剪区");
    }

    /// `scroll_to_cursor` 无 render：光标在第 6 行（索引 10）时，按缓存可视行 5 跟光标，与 `update_scroll` 同公式。
    #[test]
    fn scroll_to_cursor_follows_wrapped_row_without_render() {
        let mut ta = multiline_ta(6);
        ta.cursor = 10; // 第 6 行行首（ri=5），cursor_y = 50；visible_h=42 → scroll = 50+10-42 = 18（钳至 max=18）
        ta.scroll_to_cursor();
        assert_eq!(ta.scroll_y, 18.0, "滚到光标行，钳位后与到底一致（末行）");
        assert_eq!(ta.auto_scroll_cursor, 10, "滚到光标后认领该光标");
    }

    /// `scroll-on-set: end`：写完直接落 “到底”（哨兵值）；`scroll-on-set: caret`：写完跟光标。
    #[test]
    fn scroll_on_set_drives_view_after_set_text() {
        let mut ta = multiline_ta(6);
        ta.scroll_on_set = "end".to_string();
        ta.cursor = 0;
        ta.set_text("a\nb\nc\nd\ne\nf"); // 未变长，但 keep→end 后应哨兵越界
        assert!(ta.scroll_y >= ta.max_scroll_cache.get(), "end 应越界待钳到底");

        let mut tb = multiline_ta(6);
        tb.scroll_on_set = "caret".to_string();
        tb.set_text("a\nb\nc\nd\ne\nf"); // set_text 把光标置文末 (11)，回退逻辑行(缓存行号越界→回退逻辑行)
        assert!(tb.scroll_y > 0.0, "caret 应跟光标离开顶部");
    }

    /// 绑定重放（运行控制台的 `value: {{output_text}}`）亦须遵守 `scroll-on-set: end`，
    /// 且不变文本不重复滚动，避免每帧标脏造成刷新抖动。
    #[test]
    fn scroll_on_set_applies_to_attr_replay_only_when_changed() {
        use crate::component::widget::Widget;
        let mut ta = multiline_ta(6);
        ta.scroll_on_set = "end".into();
        ta.set_attr("value", "a\\nb\\nc\\nd\\ne\\nZ");
        assert!(ta.scroll_y >= ta.max_scroll_cache.get(), "绑定写入应贴底");
        ta.scroll_y = 0.0;
        ta.set_attr("value", "a\\nb\\nc\\nd\\ne\\nZ");
        assert_eq!(ta.scroll_y, 0.0, "相同文本不应再触发滚动");
    }
}

/// **advice §7.2** 镜像到多行框的金标：`TextArea` 同样有 `text: {{…}}` 通道，同样会在绑定
/// 重放里被陈旧模型值盖掉正在敲的内容。口径与 `input::edit_guard_tests` 逐条对齐——两框一旦
/// 分裂（单行受保护、多行被盖），比两边都没有保护更糟。
#[cfg(test)]
mod edit_guard_tests {
    use super::*;
    use crate::ui::widget_factory::{AttrReplayScope, WidgetFactory};

    /// 造一个「已聚焦并敲过字」的多行框。
    fn dirty_focused(extra: &str) -> TextArea {
        let mut ta = TextArea::new();
        ta.text = "备注".to_string();
        ta.cursor = 2;
        ta.set_focused(true);
        for c in extra.chars() {
            ta.insert_char(c);
        }
        ta
    }

    #[test]
    fn latch_follows_edits_and_focus() {
        let mut ta = TextArea::new();
        ta.insert_char('a');
        assert!(ta.editing, "键入应置位闩");
        assert!(!ta.is_editing(), "未聚焦 ⇒ 不算正在编辑");
        ta.set_focused(true);
        assert!(!ta.is_editing(), "获焦瞬间复位");
        ta.insert_char('b');
        assert!(ta.is_editing());
        ta.insert_newline();
        assert!(ta.is_editing(), "回车（多行框的核心输入）也必须置位");
        ta.backspace();
        assert!(ta.is_editing());
        ta.set_text("程序化写入");
        assert!(!ta.is_editing(), "主动推入必然落笔 ⇒ 闩复位");
    }

    #[test]
    fn replay_keeps_hands_off_editing_textarea() {
        let mut ta = dirty_focused("在敲");
        let typed = ta.text.clone();
        assert!(ta.is_editing());
        let _scope = AttrReplayScope::new();
        ta.set_attr("value", "旧备注");
        assert_eq!(ta.text, typed, "重放不得盖掉焦点内正在编辑的多行框");
    }

    /// 放行面：作用域外 / 未聚焦 / 失焦 / 旋钮关 ⇒ 一律照旧覆盖（零回归 + 两条逃生阀）。
    #[test]
    fn guard_releases_on_every_escape_hatch() {
        // ① 作用域外：应用侧显式下发必须能强制归一。
        let mut ta = dirty_focused("!");
        ta.set_attr("value", "A");
        assert_eq!(ta.text, "A", "作用域外照旧落笔");
        assert!(!ta.editing, "被接受的推入应复位闩");

        // ② 未聚焦 + 作用域内。
        let mut tb = TextArea::new();
        let _scope = AttrReplayScope::new();
        tb.insert_char('x');
        tb.set_attr("text", "B");
        assert_eq!(tb.text, "B", "未聚焦时重放照旧覆盖");
        drop(_scope);

        // ③ 失焦即解除。
        let mut tc = dirty_focused("!");
        tc.set_focused(false);
        let _scope = AttrReplayScope::new();
        tc.set_attr("text", "C");
        assert_eq!(tc.text, "C", "失焦意味着「说完了」");
        drop(_scope);

        // ④ 旋钮关 ⇒ 逐字退回旧行为（切档后立即复位，其余用例依赖默认开档）。
        WidgetFactory::set_input_edit_guard(true);
        let mut td = dirty_focused("!");
        let _scope = AttrReplayScope::new();
        WidgetFactory::set_input_edit_guard(false);
        td.set_attr("text", "D");
        WidgetFactory::set_input_edit_guard(true);
        assert_eq!(td.text, "D", "进程内旁路关闭护栏必须退回旧行为");
    }

    /// `\n` 反转义仍须生效：护栏只拦「正在编辑时的覆盖」，不该顺带改掉多行框的取值口径。
    #[test]
    fn guard_does_not_change_unescape_semantics() {
        let mut ta = TextArea::new();
        ta.set_attr("text", r#"一\n二"#);
        assert_eq!(ta.text, "一\n二", "转义换行须还原成真换行");
        assert_eq!(ta.cursor, 3, "非同值推入仍按既有语义把光标落到文末");
    }
}
