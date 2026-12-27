//! 颜色选择器组件（ColorPicker）
//! 提供色块按钮 + 弹出式调色面板（Overlay）：
//! SV 饱和度/明度面板、色相滑条、透明度滑条、预览色块、HEX/HSB/RGB 格式切换与数值显示
//! 点击色块弹出面板，面板内拖拽取色，收起时若有变化则派发 @change（值为 hex 字符串）

/// `render_value_box` 的参数包，避免长参数列表。
pub struct RenderValueBoxArgs<'a> {
    pub render: &'a mut dyn Render,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub text: &'a str,
    pub theme: &'a crate::theme::Theme,
    pub font: &'a Font,
    pub editing: bool,
}

use std::sync::{Arc, Mutex};

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::circle::Circle;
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

/// 数值显示格式
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CpFormat {
    Hex,
    Hsb,
    Rgb,
}

impl CpFormat {
    fn label(self) -> &'static str {
        match self {
            CpFormat::Hex => "HEX",
            CpFormat::Hsb => "HSB",
            CpFormat::Rgb => "RGB",
        }
    }

    fn next(self) -> Self {
        match self {
            CpFormat::Hex => CpFormat::Hsb,
            CpFormat::Hsb => CpFormat::Rgb,
            CpFormat::Rgb => CpFormat::Hex,
        }
    }
}

/// 面板内正在拖拽的滑条
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CpDrag {
    Sv,
    Hue,
    Alpha,
}

/// 与 Overlay render_fn 共享的视觉状态（值变化仅需 overlay_dirty 重绘，无需重注册）
#[derive(Clone, Copy)]
pub struct CpVisual {
    /// 色相 0..360
    pub h: f32,
    /// 饱和度 0..1
    pub s: f32,
    /// 明度 0..1
    pub v: f32,
    /// 透明度 0..1
    pub a: f32,
    /// 数值显示格式
    pub format: CpFormat,
}

/// ColorPicker 点击处理结果（供 registry / ScrollView 决定 Overlay 注册与事件派发）
pub enum CpClickAction {
    /// 未命中组件，无需处理
    Ignored,
    /// 面板保持展开。Some(entry) 需重注册 Overlay；None 仅共享视觉态变化（调用方标记 overlay_dirty）
    Keep(Option<OverlayEntry>),
    /// 面板刚展开，需注册 Overlay
    Open(Option<OverlayEntry>),
    /// 面板已收起，需注销 Overlay；Some(hex) 表示颜色有变化，需派发 @change
    Close(Option<String>),
}

/// 面板几何（矩形区域，坐标可为内容空间或屏幕空间，取决于构造时传入的 panel_y）
struct CpGeom {
    sv: CpRect,
    hue: CpRect,
    alpha: CpRect,
    chip: CpRect,
}

/// 浮点矩形，用于命中测试与绘制
struct CpRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl CpRect {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    fn contains(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.w && my >= self.y && my <= self.y + self.h
    }
}

/// 颜色选择器组件
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct ColorPicker {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 色相 0..360
    #[bind(skip)]
    pub h: f32,
    /// 饱和度 0..1
    #[bind(skip)]
    pub s: f32,
    /// 明度 0..1
    #[bind(skip)]
    pub v: f32,
    /// 透明度 0..1
    #[bind(skip)]
    pub a: f32,
    /// 数值显示格式
    pub format: CpFormat,
    /// 是否显示透明度滑条
    #[bind(skip)]
    pub show_alpha: bool,
    /// 是否展开调色面板
    #[bind(skip)]
    pub is_expanded: bool,
    /// 色块 hover 状态
    #[bind(skip)]
    pub is_hovered: bool,
    /// 面板内正在拖拽的滑条（按下时置位，鼠标释放时结束）
    pub drag: Option<CpDrag>,
    /// 所在 ScrollView 的滚动偏移（由 ScrollView 在点击/移动时写入）。Overlay 以屏幕坐标
    /// 渲染/命中，面板 y 需减去该偏移；顶层 ColorPicker 该值为 0。
    #[bind(skip)]
    pub scroll_offset: f32,
    /// 最近一次已提交（派发过 @change）的颜色快照，用于收起时 diff
    committed: (f32, f32, f32, f32),
    /// 与 overlay render_fn 共享的视觉状态
    visual: Arc<Mutex<CpVisual>>,
    /// 与 overlay render_fn 共享的数值框编辑态（字段索引 + 缓冲区），保证键入即时可见
    edit_state: Arc<Mutex<Option<(usize, String)>>>,
    /// 边框圆角
    pub border_radius: f32,
    // ===== §84 数值框键盘编辑态 =====
    /// 正在编辑的数值框索引；透明度格的编号见 `Self::alpha_field_index`。
    #[bind(skip)]
    pub editing_field: Option<usize>,
    /// 编辑缓冲区（用户键入的原始文本，回车/失焦时解析回写）。
    #[bind(skip)]
    pub edit_buffer: String,
    /// 编辑光标（按字符计）。
    #[bind(skip)]
    pub edit_cursor: usize,
}

impl ColorPicker {
    /// 面板宽度
    const PANEL_W: f32 = 264.0;
    /// 面板内边距
    const PAD: f32 = 12.0;
    /// SV 面板宽度 / 高度
    const SV_W: f32 = 240.0;
    const SV_H: f32 = 150.0;
    /// 色相/透明度滑条宽度 / 高度
    const BAR_W: f32 = 204.0;
    const BAR_H: f32 = 12.0;
    /// 色相滑条 y 偏移（相对面板顶）
    const HUE_Y: f32 = 170.0;
    /// 透明度滑条 y 偏移
    const ALPHA_Y: f32 = 190.0;
    /// 数值行 y 偏移（有/无透明度滑条）
    const FIELDS_Y_A: f32 = 212.0;
    const FIELDS_Y: f32 = 192.0;
    /// 数值框高度
    const BOX_H: f32 = 24.0;
    /// 面板高度（有/无透明度滑条）
    const PANEL_H_A: f32 = 250.0;
    const PANEL_H: f32 = 228.0;
    /// 色块与面板的间距
    const GAP: f32 = 4.0;

    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        // 默认色 #1677FF（h≈215, s≈0.91, v=1）
        let (h, s, v) = Self::rgb_to_hsv(22, 119, 255);
        Self {
            x, y, width, height,
            h, s, v,
            a: 1.0,
            format: CpFormat::Hex,
            show_alpha: true,
            is_expanded: false,
            is_hovered: false,
            drag: None,
            scroll_offset: 0.0,
            committed: (h, s, v, 1.0),
            visual: Arc::new(Mutex::new(CpVisual { h, s, v, a: 1.0, format: CpFormat::Hex })),
            edit_state: Arc::new(Mutex::new(None)),
            border_radius: 4.0,
            editing_field: None,
            edit_buffer: String::new(),
            edit_cursor: 0,
        }
    }

    fn panel_h(&self) -> f32 {
        if self.show_alpha { Self::PANEL_H_A } else { Self::PANEL_H }
    }

    /// HSV → RGB（h: 0..360, s/v: 0..1）
    fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
        let hh = (h / 60.0) % 6.0;
        let i = hh.floor();
        let f = hh - i;
        let p = v * (1.0 - s);
        let q = v * (1.0 - s * f);
        let t = v * (1.0 - s * (1.0 - f));
        let (r, g, b) = match i as i32 {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        };
        (
            (r * 255.0).round().clamp(0.0, 255.0) as u8,
            (g * 255.0).round().clamp(0.0, 255.0) as u8,
            (b * 255.0).round().clamp(0.0, 255.0) as u8,
        )
    }

    /// RGB → HSV（r/g/b: 0..255），返回 (h: 0..360, s: 0..1, v: 0..1)
    fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
        let rf = r as f32 / 255.0;
        let gf = g as f32 / 255.0;
        let bf = b as f32 / 255.0;
        let max = rf.max(gf).max(bf);
        let min = rf.min(gf).min(bf);
        let d = max - min;
        let h = if d <= 1e-6 {
            0.0
        } else if max == rf {
            60.0 * (((gf - bf) / d) % 6.0)
        } else if max == gf {
            60.0 * (((bf - rf) / d) + 2.0)
        } else {
            60.0 * (((rf - gf) / d) + 4.0)
        };
        let h = if h < 0.0 { h + 360.0 } else { h };
        let s = if max <= 1e-6 { 0.0 } else { d / max };
        (h, s, max)
    }

    /// 解析 #RGB / #RRGGBB / #RRGGBBAA 颜色字符串
    fn parse_hex(s: &str) -> Option<(u8, u8, u8, u8)> {
        let s = s.trim().trim_start_matches('#');
        let hex_val = |chars: &[char]| -> Option<u8> {
            let str2: String = chars.iter().collect();
            u8::from_str_radix(&str2, 16).ok()
        };
        let chars: Vec<char> = s.chars().collect();
        match chars.len() {
            3 => {
                let r = hex_val(&[chars[0], chars[0]])?;
                let g = hex_val(&[chars[1], chars[1]])?;
                let b = hex_val(&[chars[2], chars[2]])?;
                Some((r, g, b, 255))
            }
            6 | 8 => {
                let r = hex_val(&chars[0..2])?;
                let g = hex_val(&chars[2..4])?;
                let b = hex_val(&chars[4..6])?;
                let a = if chars.len() == 8 { hex_val(&chars[6..8])? } else { 255 };
                Some((r, g, b, a))
            }
            _ => None,
        }
    }

    /// 设置当前颜色（hex 字符串，如 #1677FF）
    pub fn set_hex(&mut self, s: &str) {
        if let Some((r, g, b, a)) = Self::parse_hex(s) {
            let (h, sv, v) = Self::rgb_to_hsv(r, g, b);
            self.h = h;
            self.s = sv;
            self.v = v;
            self.a = a as f32 / 255.0;
            self.committed = (h, sv, v, self.a);
            self.sync_visual();
        }
    }

    /// 当前颜色的 hex 字符串（大写，透明度 <1 时附加 AA 通道）
    pub fn current_hex(&self) -> String {
        let (r, g, b) = self.current_rgb();
        if self.a >= 0.999 {
            format!("#{:02X}{:02X}{:02X}", r, g, b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", r, g, b, (self.a * 255.0).round() as u8)
        }
    }

    fn current_rgb(&self) -> (u8, u8, u8) {
        Self::hsv_to_rgb(self.h, self.s, self.v)
    }

    // ===== §84 数值框键盘编辑 =====

    /// 数值框总数：HEX 1 格 + 透明度 1 格；HSB/RGB 3 格 + 透明度 1 格。
    fn field_count(&self) -> usize {
        let n = if self.format == CpFormat::Hex { 1 } else { 3 };
        n + if self.show_alpha { 1 } else { 0 }
    }

    /// 透明度格索引：与 `value_box_rects` 的 push 顺序一致（Hex=1，RGB/HSB=3）。
    fn alpha_field_index(&self) -> usize {
        if self.format == CpFormat::Hex { 1 } else { 3 }
    }

    /// 某格的当前显示文本（与渲染同源，进入编辑时作为缓冲区初值）。
    fn field_text(&self, field: usize) -> String {
        let (r, g, b) = self.current_rgb();
        if self.show_alpha && field == self.alpha_field_index() {
            return format!("{}", (self.a * 100.0).round() as i32);
        }
        match self.format {
            CpFormat::Hex => format!("#{:02X}{:02X}{:02X}", r, g, b),
            CpFormat::Hsb => match field {
                0 => format!("{}", self.h.round() as i32),
                1 => format!("{}", (self.s * 100.0).round() as i32),
                _ => format!("{}", (self.v * 100.0).round() as i32),
            },
            CpFormat::Rgb => match field {
                0 => format!("{}", r),
                1 => format!("{}", g),
                _ => format!("{}", b),
            },
        }
    }

    /// 开始编辑某格（点击数值框时调用）。返回是否进入编辑。
    pub fn begin_edit(&mut self, field: usize) -> bool {
        if field >= self.field_count() {
            return false;
        }
        self.editing_field = Some(field);
        self.edit_buffer = self.field_text(field);
        self.edit_cursor = self.edit_buffer.chars().count();
        self.sync_visual();
        true
    }

    #[inline]
    pub fn is_editing(&self) -> bool { self.editing_field.is_some() }

    /// 在光标处插入一个字符；返回是否发生了变化。
    pub fn edit_insert(&mut self, c: char) -> bool {
        if !self.is_editing() { return false; }
        let idx = self.edit_cursor.min(self.edit_buffer.len());
        self.edit_buffer.insert(idx, c);
        self.edit_cursor = self.edit_cursor.saturating_add(1);
        self.sync_visual();
        true
    }

    /// 退格：删除光标前一个字符；返回是否发生变化。
    pub fn edit_backspace(&mut self) -> bool {
        if !self.is_editing() || self.edit_cursor == 0 { return false; }
        let idx = self.edit_buffer.char_indices().nth(self.edit_cursor - 1).map(|(i, _)| i).unwrap_or(0);
        self.edit_buffer.remove(idx);
        self.edit_cursor -= 1;
        self.sync_visual();
        true
    }

    /// 光标左/右移动。
    pub fn edit_move(&mut self, delta: i32) -> bool {
        if !self.is_editing() { return false; }
        let n = self.edit_buffer.chars().count() as i32;
        let next = (self.edit_cursor as i32 + delta).clamp(0, n) as usize;
        let changed = next != self.edit_cursor;
        self.edit_cursor = next;
        changed
    }

    /// 取消编辑：丢弃缓冲区，不回写颜色。
    pub fn cancel_edit(&mut self) -> bool {
        if !self.is_editing() { return false; }
        self.editing_field = None;
        self.edit_buffer.clear();
        self.edit_cursor = 0;
        self.sync_visual();
        true
    }

    /// 提交编辑：把缓冲区解析回颜色；成功返回 `Some(hex)`（供派发 @change），失败返回 None 并保持原色。
    pub fn commit_edit(&mut self) -> Option<String> {
        let field = self.editing_field?;
        let buf = self.edit_buffer.trim().to_string();
        let (r, g, b) = self.current_rgb();
        let clamp_u8 = |v: f32| v.clamp(0.0, 255.0).round() as u8;
        let clamp_pct = |v: f32| v.clamp(0.0, 100.0) / 100.0;
        let parsed = if self.show_alpha && field == self.alpha_field_index() {
            // 透明度格：输入为 0~100 百分比，与滑条同一换算。
            let num: f32 = buf.trim_end_matches('%').parse().ok()?;
            Some((r, g, b, (clamp_pct(num) * 255.0).round() as u8))
        } else {
            match (self.format, field) {
                (CpFormat::Hex, 0) => {
                    let s = if buf.starts_with('#') { buf.clone() } else { format!("#{buf}") };
                    Self::parse_hex(&s)
                }
                (CpFormat::Rgb, 0) => {
                    let num: f32 = buf.parse().ok()?;
                    Some((clamp_u8(num), g, b, (self.a * 255.0) as u8))
                }
                (CpFormat::Rgb, 1) => {
                    let num: f32 = buf.parse().ok()?;
                    Some((r, clamp_u8(num), b, (self.a * 255.0) as u8))
                }
                (CpFormat::Rgb, 2) => {
                    let num: f32 = buf.parse().ok()?;
                    Some((r, g, clamp_u8(num), (self.a * 255.0) as u8))
                }
                (CpFormat::Hsb, 0) => {
                    let num: f32 = buf.parse().ok()?;
                    let (nr, ng, nb) = Self::hsv_to_rgb(num.clamp(0.0, 360.0), self.s, self.v);
                    Some((nr, ng, nb, (self.a * 255.0) as u8))
                }
                (CpFormat::Hsb, 1) => {
                    let num: f32 = buf.trim_end_matches('%').parse().ok()?;
                    let (nr, ng, nb) = Self::hsv_to_rgb(self.h, clamp_pct(num), self.v);
                    Some((nr, ng, nb, (self.a * 255.0) as u8))
                }
                (CpFormat::Hsb, 2) => {
                    let num: f32 = buf.trim_end_matches('%').parse().ok()?;
                    let (nr, ng, nb) = Self::hsv_to_rgb(self.h, self.s, clamp_pct(num));
                    Some((nr, ng, nb, (self.a * 255.0) as u8))
                }
                _ => None,
            }
        };
        self.editing_field = None;
        self.edit_buffer.clear();
        self.edit_cursor = 0;
        if let Some((nr, ng, nb, na)) = parsed {
            let (nh, ns, nv) = Self::rgb_to_hsv(nr, ng, nb);
            let na = na as f32 / 255.0;
            let changed = (nh, ns, nv, na) != self.committed;
            self.h = nh; self.s = ns; self.v = nv; self.a = na;
            self.committed = (nh, ns, nv, na);
            self.sync_visual();
            if changed { Some(self.current_hex()) } else { None }
        } else {
            None
        }
    }

    /// 数值框矩形（内容空间），供点击命中。与渲染布局同源。
    fn value_box_rects(&self, panel_x: f32, panel_y: f32) -> Vec<CpRect> {
        let fy = if self.show_alpha { Self::FIELDS_Y_A } else { Self::FIELDS_Y };
        let box_y = panel_y + fy;
        let start_x = panel_x + 72.0;
        let nvals = if self.format == CpFormat::Hex { 1 } else { 3 };
        let (bw, gap) = if nvals == 1 { (118.0, 0.0) } else { (38.0, 4.0) };
        let mut rects: Vec<CpRect> = (0..nvals)
            .map(|i| CpRect::new(start_x + i as f32 * (bw + gap), box_y, bw, Self::BOX_H))
            .collect();
        if self.show_alpha {
            rects.push(CpRect::new(panel_x + 196.0, box_y, 56.0, Self::BOX_H));
        }
        rects
    }

    /// 是否正在拖拽面板滑条（供 registry 做拖拽续传路由）
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// 同步共享视觉状态（供 overlay render_fn 读取）
    fn sync_visual(&self) {
        if let Ok(mut vis) = self.visual.lock() {
            vis.h = self.h;
            vis.s = self.s;
            vis.v = self.v;
            vis.a = self.a;
            vis.format = self.format;
        }
        if let Ok(mut st) = self.edit_state.lock() {
            *st = self.editing_field.map(|f| (f, self.edit_buffer.clone()));
        }
    }

    /// 面板几何。`panel_y` 由调用方决定是内容空间还是屏幕空间
    fn geom(&self, panel_x: f32, panel_y: f32) -> CpGeom {
        let pad = Self::PAD;
        CpGeom {
            sv: CpRect::new(panel_x + pad, panel_y + pad, Self::SV_W, Self::SV_H),
            hue: CpRect::new(panel_x + pad, panel_y + Self::HUE_Y, Self::BAR_W, Self::BAR_H),
            alpha: CpRect::new(panel_x + pad, panel_y + Self::ALPHA_Y, Self::BAR_W, Self::BAR_H),
            chip: CpRect::new(panel_x + pad, panel_y + if self.show_alpha { Self::FIELDS_Y_A } else { Self::FIELDS_Y }, 54.0, Self::BOX_H),
        }
    }

    /// 处理点击，返回 Overlay 动作与状态变化。
    ///
    /// 注意：`mx/my` 为内容空间坐标（与组件 x/y 同坐标系）；
    /// Overlay 命中路径传入的是屏幕坐标，调用方需先加回 scroll_offset。
    /// `source_id` 为组件在 registry 中的 id（展开时用于创建 Overlay 条目）。
    pub fn handle_click(&mut self, mx: f32, my: f32, source_id: u64) -> CpClickAction {
        // 点击色块：切换展开/收起
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height {
            if self.is_expanded {
                self.is_expanded = false;
                let changed = self.commit_close();
                return CpClickAction::Close(changed);
            }
            self.is_expanded = true;
            self.sync_visual();
            return CpClickAction::Open(Some(self.create_overlay_entry(source_id)));
        }

        if !self.is_expanded {
            return CpClickAction::Ignored;
        }

        // 面板几何（内容空间）
        let panel_x = self.x;
        let panel_y = self.y + self.height + Self::GAP;
        let g = self.geom(panel_x, panel_y);

        // 点击面板外：收起
        let in_panel = mx >= panel_x && mx <= panel_x + Self::PANEL_W
            && my >= panel_y && my <= panel_y + self.panel_h();
        if !in_panel {
            self.is_expanded = false;
            let changed = self.commit_close();
            return CpClickAction::Close(changed);
        }

        // 格式切换 chip：HEX → HSB → RGB 循环（视觉态共享，无需重注册）
        if g.chip.contains(mx, my) {
            self.format = self.format.next();
            self.sync_visual();
            return CpClickAction::Keep(None);
        }

        // SV 面板按下：开始拖拽取色
        if g.sv.contains(mx, my) {
            self.drag = Some(CpDrag::Sv);
            self.s = ((mx - g.sv.x) / Self::SV_W).clamp(0.0, 1.0);
            self.v = 1.0 - ((my - g.sv.y) / Self::SV_H).clamp(0.0, 1.0);
            self.sync_visual();
            return CpClickAction::Keep(None);
        }

        // 色相滑条（纵向放大 4px 命中容差）
        if mx >= g.hue.x - 3.0 && mx <= g.hue.x + g.hue.w + 3.0
            && my >= g.hue.y - 4.0 && my <= g.hue.y + g.hue.h + 4.0 {
            self.drag = Some(CpDrag::Hue);
            self.h = ((mx - g.hue.x) / Self::BAR_W).clamp(0.0, 1.0) * 360.0;
            self.sync_visual();
            return CpClickAction::Keep(None);
        }

        // 透明度滑条
        if self.show_alpha
            && mx >= g.alpha.x - 3.0 && mx <= g.alpha.x + g.alpha.w + 3.0
            && my >= g.alpha.y - 4.0 && my <= g.alpha.y + g.alpha.h + 4.0 {
            self.drag = Some(CpDrag::Alpha);
            self.a = ((my - g.alpha.y) / Self::BAR_H).clamp(0.0, 1.0);
            self.sync_visual();
            return CpClickAction::Keep(None);
        }

        // 数值框：点击进入编辑（§84），光标落在框尾；再次点其它框切换编辑目标。
        for (i, r) in self.value_box_rects(panel_x, panel_y).into_iter().enumerate() {
            if r.contains(mx, my) {
                self.begin_edit(i);
                self.sync_visual();
                return CpClickAction::Keep(None);
            }
        }

        // 面板内其它区域（预览块等）：退出数值编辑
        if self.cancel_edit() {
            self.sync_visual();
        }
        CpClickAction::Keep(None)
    }

    /// 处理鼠标移动（`mx/my` 为屏幕坐标），返回 (色块状态变化, 面板重绘需求)
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) -> (bool, bool) {
        let screen_y = self.y - self.scroll_offset;
        let was_hovered = self.is_hovered;
        self.is_hovered = mx >= self.x && mx <= self.x + self.width
            && my >= screen_y && my <= screen_y + self.height;

        if self.drag.is_none() || !self.is_expanded {
            return (was_hovered != self.is_hovered, false);
        }

        // 拖拽续传：屏幕坐标下更新对应滑条值
        let panel_y_screen = screen_y + self.height + Self::GAP;
        let changed = match self.drag {
            Some(CpDrag::Sv) => {
                let sv = CpRect::new(self.x + Self::PAD, panel_y_screen + Self::PAD, Self::SV_W, Self::SV_H);
                self.s = ((mx - sv.x) / sv.w).clamp(0.0, 1.0);
                self.v = 1.0 - ((my - sv.y) / Self::SV_H).clamp(0.0, 1.0);
                true
            }
            Some(CpDrag::Hue) => {
                let hue_x = self.x + Self::PAD;
                self.h = ((mx - hue_x) / Self::BAR_W).clamp(0.0, 1.0) * 360.0;
                true
            }
            Some(CpDrag::Alpha) => {
                let alpha_y = panel_y_screen + Self::ALPHA_Y;
                self.a = ((my - alpha_y) / Self::BAR_H).clamp(0.0, 1.0);
                true
            }
            None => false,
        };
        if changed {
            self.sync_visual();
        }
        (was_hovered != self.is_hovered, changed)
    }

    /// 结束拖拽（鼠标释放时调用）。若有变化则提交并返回 Some(hex)（派发 @change）
    pub fn end_drag(&mut self) -> Option<String> {
        self.drag.take()?;
        self.commit_close()
    }

    /// 收起/释放时 diff 提交：与 committed 比较，有变化则更新快照并返回 Some(hex)
    fn commit_close(&mut self) -> Option<String> {
        let cur = (self.h, self.s, self.v, self.a);
        let near = |a: f32, b: f32| (a - b).abs() < 0.004;
        let same = near(cur.0, self.committed.0) && near(cur.1, self.committed.1)
            && near(cur.2, self.committed.2) && near(cur.3, self.committed.3);
        if same {
            return None;
        }
        self.committed = cur;
        Some(self.current_hex())
    }

    /// 收起面板（外部点击/滚动时由 registry / ScrollView 调用），返回 Some(hex) 表示需派发 @change
    pub fn close_expanded(&mut self) -> Option<String> {
        if !self.is_expanded {
            return None;
        }
        self.is_expanded = false;
        self.drag = None;
        self.commit_close()
    }

    /// 创建调色面板 Overlay 条目（展开时调用），source_id 为组件在 registry 中的 id
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let screen_y = self.y - self.scroll_offset;
        let panel_x = self.x;
        let panel_y = screen_y + self.height + Self::GAP;
        let panel_h = self.panel_h();
        let show_alpha = self.show_alpha;

        // bounds 覆盖色块与面板，保证两者区域内的点击都由 Overlay 接管
        let bounds = (panel_x, screen_y, Self::PANEL_W, self.height + Self::GAP + panel_h);

        // 渲染所需状态：全部通过共享视觉态动态读取（值/格式/编辑缓冲变化无需重注册）
        let visual = Arc::clone(&self.visual);
        let edit_state = Arc::clone(&self.edit_state);

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                let vis = match visual.lock() {
                    Ok(g) => *g,
                    Err(_) => CpVisual { h: 0.0, s: 0.0, v: 1.0, a: 1.0, format: CpFormat::Hex },
                };
                let edit = edit_state.lock().ok().and_then(|g| g.clone());
                ColorPicker::render_panel(render, panel_x, panel_y, show_alpha, &vis, edit.as_ref());
            });

        let (sx, sw, sh) = (self.x, self.width, self.height);
        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                // 色块区域或面板区域
                let in_swatch = mx >= sx && mx <= sx + sw && my >= screen_y && my <= screen_y + sh;
                let in_panel = mx >= panel_x && mx <= panel_x + Self::PANEL_W
                    && my >= panel_y && my <= panel_y + panel_h;
                in_swatch || in_panel
            });

        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }

    /// 渲染调色面板（Overlay 层，坐标为屏幕坐标）
    fn render_panel(
        render: &mut dyn Render,
        panel_x: f32,
        panel_y: f32,
        show_alpha: bool,
        vis: &CpVisual,
        edit: Option<&(usize, String)>,
    ) {
        let theme = crate::theme::get_theme();
        let panel_h = if show_alpha { Self::PANEL_H_A } else { Self::PANEL_H };

        // 面板背景
        let panel_rect = Rectangle::new_with_radius(
            panel_x as i32, panel_y as i32, Self::PANEL_W as i32, panel_h as i32,
            Radius::new_with_same(Unit::Px(6)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(panel_rect,
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_dropdown_bg)))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));

        let pad = Self::PAD;
        let sv_x = panel_x + pad;
        let sv_y = panel_y + pad;
        let hue_x = panel_x + pad;
        let hue_y = panel_y + Self::HUE_Y;
        let alpha_y = panel_y + Self::ALPHA_Y;

        // ---- SV 饱和度/明度面板（逐像素生成渐变位图）----
        let sv_img = Self::build_sv_image(vis.h);
        render.draw_image(&sv_img, Self::SV_W as u32, Self::SV_H as u32, sv_x, sv_y, Self::SV_W, Self::SV_H);
        let sv_border = Rectangle::new_with_radius(
            sv_x as i32, sv_y as i32, Self::SV_W as i32, Self::SV_H as i32,
            Radius::new_with_same(Unit::Px(3)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(sv_border,
            DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));

        // SV 游标（白色圆环 + 当前色圆点）
        let scx = sv_x + vis.s * Self::SV_W;
        let scy = sv_y + (1.0 - vis.v) * Self::SV_H;
        let (cr, cg, cb) = Self::hsv_to_rgb(vis.h, vis.s, vis.v);
        render.draw_shape(Shape::Circle(ShapeAttr(Circle::new(scx, scy, 6.0),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(Color::rgb(160, 160, 160)))))));
        render.draw_shape(Shape::Circle(ShapeAttr(Circle::new(scx, scy, 3.5),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(cr, cg, cb)))))));

        // ---- 色相滑条（120x1 彩虹位图拉伸）----
        let hue_img = Self::build_hue_image();
        render.draw_image(&hue_img, 120, 1, hue_x, hue_y, Self::BAR_W, Self::BAR_H);
        let hue_border = Rectangle::new_with_radius(
            hue_x as i32, hue_y as i32, Self::BAR_W as i32, Self::BAR_H as i32,
            Radius::new_with_same(Unit::Px(3)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(hue_border,
            DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));
        let hcx = hue_x + vis.h / 360.0 * Self::BAR_W;
        render.draw_shape(Shape::Circle(ShapeAttr(Circle::new(hcx, hue_y + Self::BAR_H / 2.0, 6.5),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(Color::rgb(120, 120, 120)))))));

        // ---- 透明度滑条（棋盘格 + 透明→实色渐变位图）----
        if show_alpha {
            // 棋盘格底纹必须与透明度滑条同 y（alpha_y），误用 hue_y 会把白色棋盘底盖在色相彩虹条上，
            // 表现为面板「没有色卡/色条」。
            Self::draw_checkerboard(render, hue_x, alpha_y, Self::BAR_W, Self::BAR_H);
            let (ar, ag, ab) = Self::hsv_to_rgb(vis.h, vis.s, vis.v);
            let alpha_img: Vec<u8> = vec![ar, ag, ab, 0, ar, ag, ab, 255];
            render.draw_image(&alpha_img, 2, 1, hue_x, alpha_y, Self::BAR_W, Self::BAR_H);
            let alpha_border = Rectangle::new_with_radius(
                hue_x as i32, alpha_y as i32, Self::BAR_W as i32, Self::BAR_H as i32,
                Radius::new_with_same(Unit::Px(3)),
            );
            render.draw_shape(Shape::Rectangle(ShapeAttr(alpha_border,
                DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));
            let acx = hue_x + vis.a * Self::BAR_W;
            render.draw_shape(Shape::Circle(ShapeAttr(Circle::new(acx, alpha_y + Self::BAR_H / 2.0, 6.5),
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))))
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(Color::rgb(120, 120, 120)))))));
        }

        // ---- 预览色块（滑条右侧）----
        let pv_x = panel_x + pad + Self::BAR_W + 8.0;
        let pv_h = if show_alpha { alpha_y + Self::BAR_H - hue_y } else { Self::BAR_H };
        if vis.a < 0.999 {
            Self::draw_checkerboard(render, pv_x, hue_y, 28.0, pv_h);
        }
        let pv_color = Color::rgba(cr, cg, cb, (vis.a * 255.0).round().clamp(0.0, 255.0) as u8);
        let pv_rect = Rectangle::new_with_radius(
            pv_x as i32, hue_y as i32, 28, pv_h as i32,
            Radius::new_with_same(Unit::Px(3)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(pv_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(pv_color)))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));

        // ---- 数值行：格式 chip + 数值框 + 透明度框 ----
        let fy = if show_alpha { Self::FIELDS_Y_A } else { Self::FIELDS_Y };
        let box_y = panel_y + fy;
        let font = Font::new(theme.font_family.clone(), 10.0);

        // 格式 chip（点击循环切换 HEX/HSB/RGB）
        let chip_rect = Rectangle::new_with_radius(
            (panel_x + pad) as i32, box_y as i32, 54, Self::BOX_H as i32,
            Radius::new_with_same(Unit::Px(3)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(chip_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.surface_color)))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));
        // chip 文本不含箭头（⌄ U+2304 在 web 字体下缺字）；箭头几何绘制在文字右侧。
        let chip_text = vis.format.label().to_string();
        let chip_tw = render.get_text_width(&chip_text, 10.0);
        let chip_cx = panel_x + pad + 54.0 / 2.0;
        let chip_text_shape = Text::new(
            (chip_cx - chip_tw / 2.0 - 3.0) as i32,
            (box_y + (Self::BOX_H - 10.0) / 2.0) as i32,
            chip_text,
        ).with_font(font.clone());
        render.draw_shape(Shape::Text(ShapeAttr(chip_text_shape,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
        crate::common::icon_draw::draw_chevron(crate::common::icon_draw::DrawChevronArgs { render, cx: chip_cx + chip_tw / 2.0 + 5.0, cy: box_y + Self::BOX_H / 2.0, half_w: 3.0, half_h: 2.0, w: 1.4, color: theme.on_surface_color, dir: b'd' });

        // 数值框：正在编辑的格子显示输入缓冲区（§84），否则显示当前颜色值。
        let (r, g, b) = (cr, cg, cb);
        let mut value_texts: Vec<String> = match vis.format {
            CpFormat::Hex => vec![format!("#{:02X}{:02X}{:02X}", r, g, b)],
            CpFormat::Hsb => vec![
                format!("{}", vis.h.round() as i32),
                format!("{}%", (vis.s * 100.0).round() as i32),
                format!("{}%", (vis.v * 100.0).round() as i32),
            ],
            CpFormat::Rgb => vec![
                format!("{}", r),
                format!("{}", g),
                format!("{}", b),
            ],
        };
        let alpha_idx = if vis.format == CpFormat::Hex { 1 } else { 3 };
        if let Some((f, buf)) = edit
            && *f < value_texts.len() {
                value_texts[*f] = buf.clone();
            }
        let start_x = panel_x + 72.0;
        let (bw, gap) = if value_texts.len() == 1 { (118.0, 0.0) } else { (38.0, 4.0) };
        for (i, txt) in value_texts.iter().enumerate() {
            let bx = start_x + i as f32 * (bw + gap);
            let editing = edit.map(|(f, _)| *f == i).unwrap_or(false);
            Self::render_value_box(RenderValueBoxArgs { render, x: bx, y: box_y, w: bw, text: txt, theme: &theme, font: &font, editing });
        }

        // 透明度百分比框
        if show_alpha {
            let pct = match edit {
                Some((f, buf)) if *f == alpha_idx => buf.clone(),
                _ => format!("{}%", (vis.a * 100.0).round() as i32),
            };
            let editing = edit.map(|(f, _)| *f == alpha_idx).unwrap_or(false);
            Self::render_value_box(RenderValueBoxArgs { render, x: panel_x + 196.0, y: box_y, w: 56.0, text: &pct, theme: &theme, font: &font, editing });
        }
    }

    /// 渲染单个数值框（editing 时用主色边框标出当前输入目标）
    fn render_value_box(args: RenderValueBoxArgs<'_>) {
    let RenderValueBoxArgs { render, x, y, w, text, theme, font, editing } = args;
        let rect = Rectangle::new_with_radius(
            x as i32, y as i32, w as i32, Self::BOX_H as i32,
            Radius::new_with_same(Unit::Px(3)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_bg_normal)))
                .stroke_attr(StrokeAttr::new().line_width(if editing { 2 } else { 1 })
                    .color_style(ColorStyle::Color(if editing { theme.primary_color } else { theme.input_border_normal }))))));
        let tw = render.get_text_width(text, 10.0);
        let tshape = Text::new(
            (x + (w - tw) / 2.0) as i32,
            (y + (Self::BOX_H - 10.0) / 2.0) as i32,
            text.to_string(),
        ).with_font(font.clone());
        render.draw_shape(Shape::Text(ShapeAttr(tshape,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
    }

    /// 绘制透明棋盘格底纹（6px 格）
    fn draw_checkerboard(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32) {
        let cell = 6.0;
        // 底色
        let base = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(base,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255)))))));
        let cols = (w / cell).ceil() as usize;
        let rows = (h / cell).ceil() as usize;
        for row in 0..rows {
            for col in 0..cols {
                if (row + col) % 2 == 0 {
                    continue;
                }
                let cx = x + col as f32 * cell;
                let cy = y + row as f32 * cell;
                let cw = cell.min(x + w - cx);
                let ch = cell.min(y + h - cy);
                if cw <= 0.0 || ch <= 0.0 {
                    continue;
                }
                let rect = Rectangle::new(cx as i32, cy as i32, cw as i32, ch as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(204, 204, 204)))))));
            }
        }
    }

    /// 生成 SV 面板渐变位图（240x150 RGBA，逐像素）
    fn build_sv_image(h: f32) -> Vec<u8> {
        let w = Self::SV_W as usize;
        let hgt = Self::SV_H as usize;
        let mut data = vec![0u8; w * hgt * 4];
        for py in 0..hgt {
            let v = 1.0 - py as f32 / (hgt - 1) as f32;
            for px in 0..w {
                let s = px as f32 / (w - 1) as f32;
                let (r, g, b) = Self::hsv_to_rgb(h, s, v);
                let i = (py * w + px) * 4;
                data[i] = r;
                data[i + 1] = g;
                data[i + 2] = b;
                data[i + 3] = 255;
            }
        }
        data
    }

    /// 生成色相彩虹条位图（120x1 RGBA，拉伸绘制）
    fn build_hue_image() -> Vec<u8> {
        let mut data = Vec::with_capacity(120 * 4);
        for i in 0..120 {
            let (r, g, b) = Self::hsv_to_rgb(i as f32 / 120.0 * 360.0, 1.0, 1.0);
            data.extend_from_slice(&[r, g, b, 255]);
        }
        data
    }
}

impl Clickable for ColorPicker {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Widget for ColorPicker {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 色块按钮（调色面板由 Overlay 层绘制，保证悬浮于兄弟节点之上）
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        // 透明时先画棋盘格底
        if self.a < 0.999 {
            Self::draw_checkerboard(render, self.x, self.y, self.width, self.height);
        }

        let (r, g, b) = self.current_rgb();
        let fill = Color::rgba(r, g, b, (self.a * 255.0).round().clamp(0.0, 255.0) as u8);
        let border_color = if self.is_expanded {
            theme.input_border_focused
        } else if self.is_hovered {
            theme.input_border_hover
        } else {
            theme.input_border_normal
        };

        if radius > 0.0 {
            let rect = Rectangle::new_with_radius(
                self.x as i32, self.y as i32, self.width as i32, self.height as i32,
                Radius::new_with_same(Unit::Px(radius as i32)),
            );
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill)))
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border_color))))));
        } else {
            let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill)))
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border_color))))));
        }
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
        // value/color 需解析 hex 并同步视觉；show-alpha/format 有 sync_visual 副作用且命名/枚举特殊
        match attr_name {
            "value" | "color" => {
                self.set_hex(value);
                return;
            }
            "show-alpha" | "showAlpha" => {
                self.show_alpha = !(value == "false" || value == "0");
                self.sync_visual();
                return;
            }
            "format" => {
                self.format = match value.to_lowercase().as_str() {
                    "hsb" => CpFormat::Hsb,
                    "rgb" => CpFormat::Rgb,
                    _ => CpFormat::Hex,
                };
                self.sync_visual();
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

#[cfg(test)]
mod keyboard_edit_tests {
    use super::*;
    use crate::component::widget::widget_trait::{Widget, WidgetPtr, WidgetRegistry};

    fn picker() -> ColorPicker { ColorPicker::new(0.0, 0.0, 48.0, 24.0) }

    #[test]
    fn hex_field_commit_rewrites_color_and_returns_hex() {
        let mut p = picker();
        assert!(p.begin_edit(0));
        p.edit_buffer = "#FF0000".into();
        p.edit_cursor = 7;
        let hex = p.commit_edit().expect("合法 hex 应提交成功");
        assert_eq!(hex, "#FF0000");
        assert_eq!(p.current_hex(), "#FF0000");
        assert!(!p.is_editing());
    }

    #[test]
    fn rgb_field_commit_only_changes_selected_channel() {
        let mut p = picker();
        p.format = CpFormat::Rgb;
        p.set_hex("#000000");
        assert!(p.begin_edit(1));
        p.edit_buffer = "128".into();
        p.edit_cursor = 3;
        assert!(p.commit_edit().is_some());
        assert_eq!(p.current_rgb(), (0, 128, 0));
    }

    #[test]
    fn alpha_field_commit_rewrites_alpha() {
        let mut p = picker();
        p.set_hex("#1677FF");
        assert!(p.begin_edit(1)); // Hex：数值格 0 + 透明度格 1（与 value_box_rects 同序）
        p.edit_buffer = "50".into();
        p.edit_cursor = 2;
        assert!(p.commit_edit().is_some());
        assert!(p.current_hex().ends_with("80"), "50% ≈ 0x80，实得 {}", p.current_hex());

        // RGB/HSB 的透明度格索引为 3，不能与数值格混用。
        let mut p = picker();
        p.format = CpFormat::Rgb;
        assert!(p.begin_edit(3));
        assert_eq!(p.edit_buffer, "100"); // 默认 a=1 → 100%
    }

    #[test]
    fn cancel_edit_discards_input_and_rejects_out_of_range_field() {
        let mut p = picker();
        p.set_hex("#1677FF");
        assert!(p.begin_edit(0));
        p.edit_buffer = "#000000".into();
        assert!(p.cancel_edit());
        assert_eq!(p.current_hex(), "#1677FF");
        assert!(!p.is_editing());
        assert!(!p.begin_edit(99), "越界字段不得进入编辑");
        assert!(!p.is_editing());
    }

    #[test]
    fn cursor_editing_insert_backspace_and_move() {
        let mut p = picker();
        assert!(p.begin_edit(0));
        p.edit_buffer.clear();
        p.edit_cursor = 0;
        assert!(p.edit_insert('a'));
        assert!(p.edit_insert('b'));
        assert_eq!(p.edit_buffer, "ab");
        assert!(p.edit_backspace());
        assert_eq!(p.edit_buffer, "a");
        assert!(p.edit_move(-1));
        assert_eq!(p.edit_cursor, 0);
        assert!(!p.edit_move(-1), "左移越界应无变化");
    }

    #[test]
    fn edit_buffer_is_shared_with_overlay_render_state() {
        let mut p = picker();
        assert!(p.begin_edit(0));
        assert!(p.edit_insert('F'));
        let st = p.edit_state.lock().unwrap();
        assert_eq!(st.as_ref().map(|(f, b)| (*f, b.as_str())), Some((0, "#1677FFF")));
    }

    #[test]
    fn registry_enter_commits_and_emits_change() {
        let mut p = picker();
        p.is_expanded = true;
        assert!(p.begin_edit(0));
        p.edit_buffer = "#00FF00".into();
        p.edit_cursor = 7;
        p.sync_visual();
        let ptr: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(p) as Box<dyn Widget>));
        let mut reg = WidgetRegistry::new();
        reg.insert(9, ptr.clone());

        let events = reg.handle_key_event("Enter", Default::default());
        assert_eq!(events.len(), 1, "Enter 应提交编辑并派发一条 Change");
        let g = ptr.lock().unwrap();
        let cp = g.as_any().downcast_ref::<ColorPicker>().unwrap();
        assert_eq!(cp.current_hex(), "#00FF00");
        assert!(!cp.is_editing());
    }

    #[test]
    fn registry_routes_char_input_to_expanded_editing_picker() {
        let mut p = picker();
        p.is_expanded = true;
        assert!(p.begin_edit(0));
        let base_len = p.edit_buffer.len();
        let ptr: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(p) as Box<dyn Widget>));
        let mut reg = WidgetRegistry::new();
        reg.insert(7, ptr.clone());

        let events = reg.handle_char_input('A');
        assert_eq!(events.len(), 1, "编辑中字符应被截获，不再走空格激活/搜索");
        let g = ptr.lock().unwrap();
        let cp = g.as_any().downcast_ref::<ColorPicker>().unwrap();
        assert_eq!(cp.edit_buffer.len(), base_len + 1);
        assert!(cp.edit_buffer.ends_with('A'));
    }
}
