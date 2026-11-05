//! 分页组件模块
//! 提供翻页交互的分页控件，包含页数卡片（省略号样式 1,2,...,N）、总条数、
//! 首页/尾页/上一页/下一页按钮、每页条数内联选择、页码跳转输入框，
//! 除页数卡片外各部分均可通过属性配置显隐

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

use crate::component::widget::widget_trait::{OverlayEntry, Widget};
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

/// 分页元素类型（命中区标识）
#[derive(Clone, Debug, PartialEq)]
pub enum PgCell {
    /// 总条数文本（纯展示）
    Total,
    /// 首页按钮
    First,
    /// 上一页按钮
    Prev,
    /// 向前省略号（点击 +5 页）
    EllipsisPrev,
    /// 页数卡片（页码从 1 开始）
    Page(usize),
    /// 向后省略号（点击 -5 页）
    EllipsisNext,
    /// 下一页按钮
    Next,
    /// 尾页按钮
    Last,
    /// 每页条数选项 chip
    SizeOption(usize),
    /// 跳转输入框
    JumperBox,
    /// 跳转确认按钮 "Go"
    JumpGo,
}

/// 单个可交互元素（布局矩形 + 显示文本 + 状态）
pub struct PgElement {
    pub kind: PgCell,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
    /// 是否处于选中态（当前页卡片 / 当前条数 chip）
    pub active: bool,
    /// 是否禁用（边界页码 / 越界省略号）
    pub disabled: bool,
    /// 文本是否为纯展示（Total：无边框无交互）
    pub plain: bool,
}

/// 卡片尺寸与间距常量（布局与渲染共用，保证命中区一致）
const CARD_W: f32 = 32.0;
const CARD_H: f32 = 28.0;
const GAP: f32 = 6.0;
const FONT: f32 = 12.0;

/// 每页条数下拉浮层的行高与内边距（面板几何/渲染/命中三处共用）
const SIZE_ITEM_H: f32 = 28.0;
const SIZE_PAD: f32 = 4.0;

/// 文本宽度估算（与 locate.rs estimate_text_width 约定一致：CJK 1.0em、ASCII 0.6em）
/// 因 handle_mouse_move 无 render 参数，命中布局必须与渲染一样使用纯估算
fn estimate_text_width(text: &str, font_size: f32) -> f32 {
    text.chars()
        .map(|c| if (c as u32) > 0x2E80 { 1.0 } else { 0.6 })
        .sum::<f32>() * font_size
}

/// push 一个文本按钮式元素（宽度按文本估算 + 左右内边距 16px）
fn push_btn(els: &mut Vec<PgElement>, x: &mut f32, cy: f32, kind: PgCell, text: String, active: bool, disabled: bool) {
    let w = estimate_text_width(&text, FONT) + 16.0;
    els.push(PgElement { kind, x: *x, y: cy, w, h: CARD_H, text, active, disabled, plain: false });
    *x += w + GAP;
}

/// push 一个固定宽度卡片式元素
fn push_card(els: &mut Vec<PgElement>, x: &mut f32, cy: f32, kind: PgCell, text: String, active: bool, disabled: bool) {
    els.push(PgElement { kind, x: *x, y: cy, w: CARD_W, h: CARD_H, text, active, disabled, plain: false });
    *x += CARD_W + GAP;
}

/// 分页状态快照（调用方用于 diff 判定派发 Change/SizeChange 事件）
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PgSnapshot {
    pub current: usize,
    pub page_size: usize,
    pub total: usize,
}

/// 分页控件结构体
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Pagination {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 总条数
    #[bind(skip)]
    pub total: usize,
    /// 每页条数
    #[bind(skip)]
    pub page_size: usize,
    /// 当前页码（1-based）
    #[bind(skip)]
    pub current: usize,
    /// 每页条数可选项
    pub page_size_options: Vec<usize>,
    /// 是否显示总条数
    pub show_total: bool,
    /// 是否显示首页按钮
    pub show_first: bool,
    /// 是否显示尾页按钮
    pub show_last: bool,
    /// 是否显示上一页按钮
    pub show_prev: bool,
    /// 是否显示下一页按钮
    pub show_next: bool,
    /// 是否显示跳转输入框
    pub show_jumper: bool,
    /// 是否显示每页条数选择
    #[bind("show-size-changer", "show-size")]
    pub show_size: bool,
    /// 每页条数选择器呈现形式：true=下拉浮层（点触发按钮弹层覆盖兄弟节点），false=内联 chips
    #[bind(skip)]
    pub size_dropdown: bool,
    /// 每页条数下拉是否处于展开态（仅 size_dropdown=true 时有意义）
    #[bind(skip)]
    pub size_expanded: bool,
    /// ScrollView 内部件时内容坐标→屏幕坐标的滚动偏移（顶层为 0），用于下拉浮层定锚
    #[bind(skip)]
    pub scroll_offset: f32,
    /// 悬停命中的元素索引（handle_move 时刷新）
    #[bind(skip)]
    hover_idx: Option<usize>,
    /// 跳转输入框是否聚焦
    #[bind(skip)]
    pub jumper_focused: bool,
    /// 跳转输入框缓存文本
    #[bind(skip)]
    pub jumper_text: String,
    /// 上次派发事件时的状态快照
    last_snapshot: PgSnapshot,
}

impl Pagination {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let h = if height > 1.0 { height } else { CARD_H + 8.0 };
        Self {
            x, y, width, height: h,
            total: 100,
            page_size: 10,
            current: 1,
            page_size_options: vec![10, 20, 50, 100],
            show_total: true,
            show_first: true,
            show_last: true,
            show_prev: false,
            show_next: false,
            show_jumper: true,
            show_size: true,
            size_dropdown: true,
            size_expanded: false,
            scroll_offset: 0.0,
            hover_idx: None,
            jumper_focused: false,
            jumper_text: String::new(),
            last_snapshot: PgSnapshot { current: 1, page_size: 10, total: 100 },
        }
    }

    /// 总页数（至少 1 页）
    pub fn page_count(&self) -> usize {
        if self.page_size == 0 {
            return 1;
        }
        (self.total + self.page_size - 1) / self.page_size
    }

    /// 夹取当前页到 [1, page_count]
    fn clamp_current(&mut self) {
        self.current = self.current.clamp(1, self.page_count());
    }

    /// 生成分页元素序列（确定性纯估算布局，从左到右依次排列，垂直居中）
    ///
    /// 渲染、点击命中、悬停命中三处共用此函数，保证命中区与绘制完全一致
    pub fn elements(&self) -> Vec<PgElement> {
        let count = self.page_count();
        let cur = self.current;
        let cy = self.y + (self.height - CARD_H) / 2.0;
        let mut els: Vec<PgElement> = Vec::new();
        let mut x = self.x + 2.0;

        // ---- 总条数 ----
        if self.show_total {
            let text = format!("共 {} 条", self.total);
            let w = estimate_text_width(&text, FONT);
            els.push(PgElement { kind: PgCell::Total, x, y: cy, w, h: CARD_H, text, active: false, disabled: false, plain: true });
            x += w + GAP + 4.0;
        }

        // ---- 首页 / 上一页 ----
        if self.show_first {
            push_btn(&mut els, &mut x, cy, PgCell::First, "首页".to_string(), false, cur <= 1);
        }
        if self.show_prev {
            push_card(&mut els, &mut x, cy, PgCell::Prev, "<".to_string(), false, cur <= 1);
        }

        // ---- 页数卡片序列（省略号样式） ----
        // 规则：总页数 <= 7 全显；否则恒显首尾页，当前页 ±1 窗口并夹取到合法区间，间隙用省略号
        let mut cells: Vec<PgCell> = Vec::new();
        if count <= 7 {
            cells.extend((1..=count).map(PgCell::Page));
        } else {
            // 窗口起止：当前页 ±1 并夹取，靠边界时自动扩到 3 页窗口（保证与首/尾页间隙 > 1）
            let mut start = cur.saturating_sub(1).max(2);
            let mut end = (cur + 1).min(count - 1);
            if cur <= 3 {
                start = 2;
                end = 4;
            } else if cur >= count - 2 {
                start = count - 3;
                end = count - 1;
            }
            cells.push(PgCell::Page(1));
            if start > 2 {
                // 省略号位于当前页之前：点击向前跳 5 页
                cells.push(PgCell::EllipsisPrev);
            }
            cells.extend((start..=end).map(PgCell::Page));
            if end < count - 1 {
                // 省略号位于当前页之后：点击向后跳 5 页
                cells.push(PgCell::EllipsisNext);
            }
            cells.push(PgCell::Page(count));
        }

        for cell in cells {
            match cell {
                PgCell::EllipsisPrev => {
                    let disabled = cur + 5 > count;
                    push_card(&mut els, &mut x, cy, PgCell::EllipsisPrev, "...".to_string(), false, disabled);
                }
                PgCell::EllipsisNext => {
                    let disabled = cur.saturating_sub(5) < 1;
                    push_card(&mut els, &mut x, cy, PgCell::EllipsisNext, "...".to_string(), false, disabled);
                }
                PgCell::Page(p) => {
                    push_card(&mut els, &mut x, cy, PgCell::Page(p), p.to_string(), p == cur, false);
                }
                _ => {}
            }
        }

        // ---- 下一页 / 尾页 ----
        if self.show_next {
            push_card(&mut els, &mut x, cy, PgCell::Next, ">".to_string(), false, cur >= count);
        }
        if self.show_last {
            push_btn(&mut els, &mut x, cy, PgCell::Last, "尾页".to_string(), false, cur >= count);
        }

        // ---- 每页条数选择：下拉触发按钮 / 内联 chips ----
        if self.show_size && !self.page_size_options.is_empty() {
            x += 4.0;
            if self.size_dropdown {
                // 折叠态：仅显示当前 "N条/页 ▾" 单按钮，点击弹出浮层列表
                let text = format!("{}条/页 ▾", self.page_size);
                let w = estimate_text_width(&text, FONT) + 14.0;
                let active = self.size_expanded;
                els.push(PgElement { kind: PgCell::SizeOption(self.page_size), x, y: cy, w, h: CARD_H, text, active, disabled: false, plain: false });
                x += w + 4.0;
            } else {
                // 内联 chips：每个可选项平铺一排，点击直接切换
                for s in self.page_size_options.clone() {
                    let text = format!("{}条/页", s);
                    let w = estimate_text_width(&text, FONT) + 14.0;
                    let active = s == self.page_size;
                    els.push(PgElement { kind: PgCell::SizeOption(s), x, y: cy, w, h: CARD_H, text, active, disabled: false, plain: false });
                    x += w + 4.0;
                }
            }
        }

        // ---- 跳转输入框 + Go ----
        if self.show_jumper {
            x += 4.0;
            let label = "跳转至".to_string();
            let lw = estimate_text_width(&label, FONT);
            els.push(PgElement { kind: PgCell::Total, x, y: cy, w: lw, h: CARD_H, text: label, active: false, disabled: false, plain: true });
            x += lw + 4.0;
            let box_w = 44.0;
            els.push(PgElement { kind: PgCell::JumperBox, x, y: cy, w: box_w, h: CARD_H, text: String::new(), active: false, disabled: false, plain: false });
            x += box_w + 4.0;
            push_btn(&mut els, &mut x, cy, PgCell::JumpGo, "Go".to_string(), false, false);
        }

        els
    }

    /// 命中检测：返回鼠标坐标命中的元素索引
    fn hit_test(&self, els: &[PgElement], mx: f32, my: f32) -> Option<usize> {
        els.iter().position(|e| {
            !e.plain && mx >= e.x && mx <= e.x + e.w && my >= e.y && my <= e.y + e.h
        })
    }

    /// 应用点击：根据命中元素修改分页状态，返回是否发生了状态变化
    pub fn apply_click(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_point_inside(mx, my) {
            self.jumper_focused = false;
            self.hover_idx = None;
            return false;
        }
        let els = self.elements();
        let hit = self.hit_test(&els, mx, my);
        self.hover_idx = hit;

        // 记录交互前状态用于判断是否变化
        let before = (self.current, self.page_size);

        match hit {
            Some(i) => match els[i].kind.clone() {
                PgCell::Page(p) => self.current = p,
                PgCell::First => self.current = 1,
                PgCell::Last => self.current = self.page_count(),
                PgCell::Prev => self.current = self.current.saturating_sub(1).max(1),
                PgCell::Next => {
                    let c = self.page_count();
                    self.current = (self.current + 1).min(c);
                }
                PgCell::EllipsisPrev => {
                    let c = self.page_count();
                    self.current = (self.current + 5).min(c);
                }
                PgCell::EllipsisNext => self.current = self.current.saturating_sub(5).max(1),
                PgCell::SizeOption(s) => {
                    if self.size_dropdown {
                        // 下拉模式：点击触发按钮切换展开（调用方据 size_expanded 变化注册/注销 Overlay）
                        self.size_expanded = !self.size_expanded;
                        return true;
                    } else if s != self.page_size && s > 0 {
                        self.page_size = s;
                        self.clamp_current();
                    }
                }
                PgCell::JumperBox => {
                    self.jumper_focused = true;
                    return true; // 聚焦本身就是状态变化（需要重绘光标）
                }
                PgCell::JumpGo => {
                    if let Ok(p) = self.jumper_text.parse::<usize>() {
                        let c = self.page_count();
                        if (1..=c).contains(&p) {
                            self.current = p;
                        }
                    }
                    self.jumper_focused = false;
                    self.jumper_text.clear();
                }
                PgCell::Total => {}
            },
            // 点击卡片间空白：保持现状，仅刷新悬停
            None => {}
        }

        self.clamp_current();
        let changed = before != (self.current, self.page_size);
        // 命中索引变化也需要重绘（悬停高亮）
        changed || hit.is_some()
    }

    /// 处理鼠标移动：更新悬停高亮，返回悬停状态是否变化（变化则需重绘）
    pub fn handle_move(&mut self, mx: f32, my: f32) -> bool {
        let new_hover = if self.is_point_inside(mx, my) {
            let els = self.elements();
            self.hit_test(&els, mx, my)
        } else {
            None
        };
        let changed = new_hover != self.hover_idx;
        self.hover_idx = new_hover;
        changed
    }

    /// 输入字符（仅跳转输入框聚焦时生效，只接受数字，最长 5 位）
    pub fn on_char(&mut self, ch: char) -> bool {
        if self.jumper_focused && ch.is_ascii_digit() && self.jumper_text.len() < 5 {
            self.jumper_text.push(ch);
            return true;
        }
        false
    }

    /// 退格键（跳转输入框聚焦时删除末位字符）
    pub fn on_backspace(&mut self) -> bool {
        if self.jumper_focused && self.jumper_text.pop().is_some() {
            return true;
        }
        false
    }

    /// 回车键（提交跳转）
    pub fn on_enter(&mut self) -> bool {
        if !self.jumper_focused {
            return false;
        }
        let before = self.current;
        if let Ok(p) = self.jumper_text.parse::<usize>() {
            let c = self.page_count();
            if (1..=c).contains(&p) {
                self.current = p;
            }
        }
        self.jumper_focused = false;
        self.jumper_text.clear();
        self.current != before
    }

    /// 取消跳转输入聚焦（Esc 或焦点转移）
    pub fn on_escape(&mut self) -> bool {
        if self.jumper_focused {
            self.jumper_focused = false;
            self.jumper_text.clear();
            return true;
        }
        false
    }

    /// 清除悬停高亮（鼠标离开组件或弹层遮挡时调用），返回是否变化
    pub fn clear_hover(&mut self) -> bool {
        if self.hover_idx.is_some() {
            self.hover_idx = None;
            return true;
        }
        false
    }

    /// 清除全部交互态（聚焦/悬停），返回是否变化
    pub fn clear_interaction(&mut self) -> bool {
        let mut changed = false;
        if self.hover_idx.take().is_some() {
            changed = true;
        }
        if std::mem::take(&mut self.jumper_focused) {
            self.jumper_text.clear();
            changed = true;
        }
        changed
    }

    /// 当前状态快照
    pub fn snapshot(&self) -> PgSnapshot {
        PgSnapshot { current: self.current, page_size: self.page_size, total: self.total }
    }

    /// 调用方派发事件后确认快照已同步
    pub fn commit_snapshot(&mut self) {
        self.last_snapshot = self.snapshot();
    }

    /// 快照是否相对上次派发发生了变化（页码或每页条数）
    pub fn snapshot_diff(&self) -> Option<PgSnapshot> {
        let now = self.snapshot();
        if now != self.last_snapshot {
            Some(now)
        } else {
            None
        }
    }

    pub fn is_jumper_focused(&self) -> bool {
        self.jumper_focused
    }

    /// 每页条数下拉当前是否处于展开态（且下拉模式启用）——供 registry 点外收起/Overlay 命中判定
    pub fn is_size_expanded(&self) -> bool {
        self.size_dropdown && self.show_size && !self.page_size_options.is_empty() && self.size_expanded
    }

    /// 收起每页条数下拉，返回是否发生变化
    pub fn collapse_size_dropdown(&mut self) -> bool {
        if self.size_expanded {
            self.size_expanded = false;
            true
        } else {
            false
        }
    }

    /// 触发按钮矩形（content 坐标）：从 elements() 里取 SizeOption，命中/几何口径一致
    fn size_toggle_rect(&self) -> Option<(f32, f32, f32, f32)> {
        self.elements()
            .iter()
            .find(|e| matches!(e.kind, PgCell::SizeOption(_)))
            .map(|e| (e.x, e.y, e.w, e.h))
    }

    /// 下拉列表面板几何（**屏幕坐标**）：(x, y, w, h, item_h)
    ///
    /// 面板定锚在触发按钮正下方；内部件按 scroll_offset 把 content 坐标折算成屏幕坐标，
    /// 与 Select/DatePicker 的 Overlay 定锚口径一致（面板不随内容滚动）。
    pub fn size_panel_geom(&self) -> (f32, f32, f32, f32, f32) {
        let (tx, ty, tw, th) = self.size_toggle_rect().unwrap_or((self.x, self.y, 96.0, CARD_H));
        let screen_ty = ty - self.scroll_offset;
        let n = self.page_size_options.len().max(1) as f32;
        let panel_w = tw.max(96.0);
        let panel_h = SIZE_PAD * 2.0 + n * SIZE_ITEM_H;
        let panel_y = screen_ty + th + 2.0;
        (tx, panel_y, panel_w, panel_h, SIZE_ITEM_H)
    }

    /// 命中下拉面板中的某个条数值（屏幕坐标），越界或未落在面板返回 None
    fn size_item_at(&self, mx: f32, my: f32) -> Option<usize> {
        let (px, py, pw, ph, ih) = self.size_panel_geom();
        if mx < px || mx > px + pw || my < py || my > py + ph {
            return None;
        }
        let rel = my - py - SIZE_PAD;
        if rel < 0.0 {
            return None;
        }
        let idx = (rel / ih) as usize;
        self.page_size_options.get(idx).copied()
    }

    /// 处理下拉浮层内的点击（屏幕坐标）：命中条选项则切换 page_size 并夹取当前页，随后收起。
    /// 调用方以 snapshot diff 判定是否派发 @sizechange/@change。
    pub fn handle_overlay_click(&mut self, mx: f32, my: f32) {
        if let Some(s) = self.size_item_at(mx, my) {
            if s != self.page_size && s > 0 {
                self.page_size = s;
                self.clamp_current();
            }
        }
        self.size_expanded = false;
    }

    /// 创建每页条数下拉浮层的 Overlay 条目（展开时调用），source_id 为组件在 registry 中的 id
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let (px, py, pw, ph, ih) = self.size_panel_geom();
        let pad = SIZE_PAD;
        // 渲染所需状态快照（面板内容确定，无动态 hover，避免重注册）
        let options = self.page_size_options.clone();
        let current = self.page_size;
        let bounds = (px, py, pw, ph);

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                Pagination::render_size_panel(render, px, py, pw, ph, pad, ih, &options, current);
            });
        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                mx >= px && mx <= px + pw && my >= py && my <= py + ph
            });

        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }

    /// 渲染每页条数下拉面板（Overlay 层，屏幕坐标）：圆角背景 + 边框 + 逐行选项，当前项高亮
    fn render_size_panel(
        render: &mut dyn Render,
        px: f32, py: f32, pw: f32, ph: f32,
        pad: f32, ih: f32,
        options: &[usize],
        current: usize,
    ) {
        let theme = crate::theme::get_theme();
        let primary = Color::rgb(64, 159, 255);
        let border_c = Color::rgb(220, 221, 230);
        let text_c = Color::rgb(96, 98, 102);
        let panel_bg = Color::rgb(255, 255, 255);

        // 面板底板 + 描边
        let rect = Rectangle::new_with_radius(
            px as i32, py as i32, pw as i32, ph as i32,
            Radius::new_with_same(Unit::Px(4)),
        );
        let draw = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(panel_bg)))
            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border_c)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw)));

        // 逐行选项
        let mut ry = py + pad;
        for &s in options {
            let active = s == current;
            let (bg, fg) = if active {
                (primary, Color::rgb(255, 255, 255))
            } else {
                (panel_bg, text_c)
            };
            if active {
                let row = Rectangle::new((px + 2.0) as i32, ry as i32, (pw - 4.0) as i32, ih as i32);
                let rdraw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(row, rdraw)));
            }
            let label = format!("{}条/页", s);
            let tw = estimate_text_width(&label, FONT);
            let tx = px + (pw - tw) / 2.0;
            let ty = ry + (ih - FONT) / 2.0;
            let text = Text::new(tx as i32, ty as i32, label)
                .with_font(Font::new(theme.font_family.clone(), FONT));
            let tdraw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg)));
            render.draw_shape(Shape::Text(ShapeAttr(text, tdraw)));
            ry += ih;
        }
    }

    fn is_point_inside(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }
}

impl Clickable for Pagination {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        self.apply_click(mx, my)
    }

    fn handle_mouse_release(&mut self) {}

    fn is_pressed(&self) -> bool {
        false
    }
}

impl Hoverable for Pagination {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.handle_move(mx, my);
    }

    fn is_hovered(&self) -> bool {
        self.hover_idx.is_some()
    }
}

impl Pagination {
    pub fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // Element UI 风格配色
        let primary = Color::rgb(64, 159, 255); // #409EFF 选中态
        let border_c = Color::rgb(220, 221, 230); // #dcdfe6 常规边框
        let text_c = Color::rgb(96, 98, 102); // #606266 常规文字
        let disabled_c = Color::rgb(192, 196, 204); // #c0c4cc 禁用
        let card_bg = Color::rgb(255, 255, 255);

        // 先用不透明背景填充自身区域，清除旧内容（避免增量渲染残影）
        let bg_draw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.background_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32),
            bg_draw,
        )));

        let els = self.elements();
        for (i, e) in els.iter().enumerate() {
            let hovered = self.hover_idx == Some(i);

            // 纯展示文本（总条数 / 跳转至 标签）
            if e.plain {
                let text = Text::new(e.x as i32, (e.y + (e.h - FONT) / 2.0) as i32, e.text.clone())
                    .with_font(Font::new(theme.font_family.clone(), FONT));
                let draw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_c)));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw)));
                continue;
            }

            let is_box = matches!(e.kind, PgCell::JumperBox);
            let jumper_active = is_box && self.jumper_focused;
            // 跳转输入框显示实时缓存文本，其余元素显示布局阶段确定的文本
            let display_text = if is_box { self.jumper_text.clone() } else { e.text.clone() };

            // 状态色：禁用 > 选中 > 悬停/聚焦 > 常规（悬停/选中用主色描边+文字，Element UI 翻页风格）
            let (border_color, tcolor, fill) = if e.disabled {
                (border_c, disabled_c, card_bg)
            } else if e.active {
                (primary, Color::rgb(255, 255, 255), primary)
            } else if hovered || jumper_active {
                (primary, primary, card_bg)
            } else {
                (border_c, text_c, card_bg)
            };

            let rect = Rectangle::new_with_radius(
                e.x as i32, e.y as i32, e.w as i32, e.h as i32,
                Radius::new_with_same(Unit::Px(4)),
            );
            let draw = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill)))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw)));

            // 卡片文本水平/垂直居中（宽度用同一估算函数，保证与命中布局一致）
            if !display_text.is_empty() || jumper_active {
                let tw = estimate_text_width(&display_text, FONT);
                let tx = e.x + (e.w - tw) / 2.0;
                let ty = e.y + (e.h - FONT) / 2.0;
                let text = Text::new(tx as i32, ty as i32, display_text)
                    .with_font(Font::new(theme.font_family.clone(), FONT));
                let tdraw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(tcolor)));
                render.draw_shape(Shape::Text(ShapeAttr(text, tdraw)));

                // 聚焦光标（输入文本后绘制竖线）
                if jumper_active {
                    let cx = e.x + (e.w + tw) / 2.0 + 1.0;
                    let cursor = Rectangle::new(cx as i32, (e.y + 6.0) as i32, 1, (e.h - 12.0) as i32);
                    let cdraw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(primary)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(cursor, cdraw)));
                }
            }
        }
    }
}

impl Widget for Pagination {
    fn render(&self, render: &mut dyn Render) {
        Pagination::render(self, render);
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

    fn as_clickable(&mut self) -> Option<&mut dyn crate::component::widget::widget_trait::Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // total/page-size/current 变更后需夹取当前页；page-size-options 需逗号解析——均手动处理
        match attr_name {
            "total" => {
                if let Ok(v) = value.parse::<usize>() {
                    self.total = v;
                    self.clamp_current();
                }
                return;
            }
            "page-size" => {
                if let Ok(v) = value.parse::<usize>() {
                    if v > 0 {
                        self.page_size = v;
                        self.clamp_current();
                    }
                }
                return;
            }
            "current" => {
                if let Ok(v) = value.parse::<usize>() {
                    self.current = v;
                    self.clamp_current();
                }
                return;
            }
            "page-size-options" => {
                // 逗号分隔，如 "10,20,50,100"
                let opts: Vec<usize> = value.split(',')
                    .filter_map(|s| s.trim().parse::<usize>().ok())
                    .filter(|s| *s > 0)
                    .collect();
                if !opts.is_empty() {
                    self.page_size_options = opts;
                }
                return;
            }
            "size-mode" | "page-size-mode" | "size-dropdown" => {
                // 每页条数选择器形式：dropdown/select=下拉浮层（默认），chips/inline=内联 chips
                match value.trim().to_lowercase().as_str() {
                    "chips" | "inline" | "buttons" | "false" => self.size_dropdown = false,
                    _ => self.size_dropdown = true,
                }
                self.size_expanded = false;
                return;
            }
            _ => {}
        }
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl crate::component::widget::widget_trait::Clickable for Pagination {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 默认为下拉形式，且初始收起
    #[test]
    fn default_is_dropdown_and_collapsed() {
        let pg = Pagination::new(0.0, 0.0, 400.0, 40.0);
        assert!(pg.size_dropdown);
        assert!(!pg.size_expanded);
        assert!(!pg.is_size_expanded());
    }

    /// set_attr size-mode 在下拉/内联 chips 间切换
    #[test]
    fn set_attr_size_mode_toggles_dropdown_and_chips() {
        let mut pg = Pagination::new(0.0, 0.0, 400.0, 40.0);
        pg.set_attr("size-mode", "chips");
        assert!(!pg.size_dropdown);
        pg.set_attr("size-mode", "dropdown");
        assert!(pg.size_dropdown);
        pg.set_attr("page-size-mode", "inline");
        assert!(!pg.size_dropdown);
    }

    /// 下拉模式 elements() 仅产出一个触发按钮（文本含 ▾），chips 模式产出全部可选项
    #[test]
    fn elements_dropdown_single_trigger_vs_chips_all_options() {
        let mut pg = Pagination::new(0.0, 0.0, 400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50];
        pg.page_size = 20;
        pg.size_dropdown = true;
        let els_dd = pg.elements();
        let dd: Vec<&PgElement> = els_dd.iter().filter(|e| matches!(e.kind, PgCell::SizeOption(_))).collect();
        assert_eq!(dd.len(), 1);
        assert!(dd[0].text.contains('▾'));
        assert!(dd[0].text.starts_with("20"));

        pg.size_dropdown = false;
        let els_chips = pg.elements();
        let chips: Vec<&PgElement> = els_chips.iter().filter(|e| matches!(e.kind, PgCell::SizeOption(_))).collect();
        assert_eq!(chips.len(), 3);
    }

    /// 点击触发按钮切换展开态；下拉展开时 is_size_expanded 为真
    #[test]
    fn click_trigger_toggles_expanded() {
        // 足够宽，确保各元素（含每页条数触发按钮）都落在控件 bounds 内
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.size_dropdown = true;
        let (tx, ty, tw, th) = pg.size_toggle_rect().expect("dropdown mode should expose a size trigger");
        let (cx, cy) = (tx + tw / 2.0, ty + th / 2.0);
        assert!(pg.apply_click(cx, cy));
        assert!(pg.size_expanded);
        assert!(pg.is_size_expanded());
        assert!(pg.collapse_size_dropdown());
        assert!(!pg.size_expanded);
    }

    /// 下拉面板内命中某个条选项：切换 page_size 并收起
    #[test]
    fn overlay_click_selects_size_and_collapses() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50];
        pg.page_size = 10;
        pg.size_dropdown = true;
        pg.size_expanded = true;
        let (_px, py, _pw, _ph, ih) = pg.size_panel_geom();
        // 第二行（20 条/页）中心：py + SIZE_PAD + ih*1.5
        let my = py + SIZE_PAD + ih * 1.5;
        let mx = _px + 4.0;
        pg.handle_overlay_click(mx, my);
        assert_eq!(pg.page_size, 20);
        assert!(!pg.size_expanded);
    }

    /// chips 模式点击某个 chip 直接切换 page_size（不展开下拉）
    #[test]
    fn chips_click_switches_page_size_directly() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50];
        pg.page_size = 10;
        pg.size_dropdown = false;
        let chip = pg.elements().into_iter()
            .find(|e| e.kind == PgCell::SizeOption(50))
            .expect("chips mode should expose SizeOption(50)");
        let (cx, cy) = (chip.x + chip.w / 2.0, chip.y + chip.h / 2.0);
        pg.apply_click(cx, cy);
        assert_eq!(pg.page_size, 50);
        assert!(!pg.size_expanded);
    }
}
