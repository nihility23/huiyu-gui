use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

use crate::component::widget::widget_trait::{
    Clickable, OverlayClickFn, OverlayEntry, OverlayRenderFn, Widget,
};

/// 子菜单展开方向（相对触发器中心）
#[derive(Clone, Copy, PartialEq)]
pub enum SpeedDialDirection {
    Up,
    Down,
    Left,
    Right,
}

/// 子项排布方式
#[derive(Clone, Copy, PartialEq)]
pub enum SpeedDialArrangement {
    /// 线性单排
    Linear,
    /// 网格（纵向 2 列 / 横向 2 行）
    Grid,
}

/// 子项外观形状
#[derive(Clone, Copy, PartialEq)]
pub enum SpeedDialItemShape {
    /// 纯图标圆钮
    Circle,
    /// 图标 + 文字横排胶囊
    Pill,
}

/// SpeedDial 子项数据（L1 数据子项，非真实 Widget，仿 MenuBar::MenuItem）。
#[derive(Clone)]
pub struct SpeedDialItem {
    /// 文本标签（Pill 形状右侧文字；Circle 形状可留空）
    pub label: String,
    /// 图标字形（emoji / unicode 符号）
    pub icon: Option<String>,
    /// 是否可用（false 置灰、不派发）
    pub enabled: bool,
    /// 子项背景覆盖色
    pub background_color: Option<Color>,
    /// @click 回调 handler 名（点击该子项时冒泡派发）
    pub click_handler: Option<String>,
}

impl SpeedDialItem {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            icon: None,
            enabled: true,
            background_color: None,
            click_handler: None,
        }
    }

    pub fn with_icon(mut self, icon: String) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn with_background_color(mut self, color: Color) -> Self {
        self.background_color = Some(color);
        self
    }

    pub fn with_click_handler(mut self, handler: &str) -> Self {
        self.click_handler = Some(handler.to_string());
        self
    }
}

/// SpeedDial 按下处理结果（供 registry 决定 Overlay 注册/注销与事件派发，仿 MenuBarClickAction）。
///
/// 坐标语义：`mx/my` 为内容空间坐标（与触发器 x/y 同坐标系）；Overlay 命中路径传入屏幕坐标，
/// 调用方需先加回 scroll_offset（与 MenuBar 一致）。
pub enum SpeedDialPressAction {
    /// 未命中组件，无需处理
    Ignored,
    /// 按下落在触发器：进入「点击/拖动」待判定态，暂不改 Overlay，等待移动越过阈值或释放
    StartDrag,
    /// 展开/重注册子菜单 Overlay
    Expand(OverlayEntry),
    /// 收起子菜单：需重注册为仅触发器态；Some(handler) 表示选中了带 @click 的子项
    CollapseWith(Option<String>),
}

/// 悬浮按钮 / 快速展开菜单（Speed-Dial）。
///
/// 基础层常驻一个圆形触发钮（仿 MenuBar），点击后以非模态 Overlay 展开一组子项
/// （仿 ContextMenu 的数据子项 + 自绘），支持 linear/grid 排布、circle/pill 外观、
/// 可选圆角背景面板、点击外部收起、子项 @click 派发。
pub struct SpeedDial {
    /// DSL 字符串标识（`id: xxx`）
    pub id: String,
    /// DSL 名称标识（`name: xxx`），供按名 show/hide/toggle（浮层显隐门控）
    pub name: String,
    /// 是否可见（浮层组件：控制常驻 Overlay 的注册/注销，默认 false，由分类页 show 显示）
    pub is_visible: bool,
    /// 触发器左上角 x（内容坐标）
    pub x: f32,
    /// 触发器左上角 y（内容坐标）
    pub y: f32,
    /// 触发器宽度
    pub width: f32,
    /// 触发器高度
    pub height: f32,
    /// 触发器图标字形
    pub icon: String,
    /// 触发器背景色
    pub bg_color: Color,
    /// 触发器图标颜色
    pub icon_color: Color,
    /// 展开方向
    pub direction: SpeedDialDirection,
    /// 排布方式
    pub arrangement: SpeedDialArrangement,
    /// 子项外观
    pub item_shape: SpeedDialItemShape,
    /// 子项尺寸（圆直径 / 胶囊高度）
    pub item_size: f32,
    /// 子项宽度（仅 Pill 生效，圆钮忽略）
    pub item_width: f32,
    /// 子项间距
    pub spacing: f32,
    /// 是否绘制子菜单圆角背景面板
    pub show_panel_bg: bool,
    /// 面板背景色
    pub panel_bg_color: Color,
    /// 面板圆角半径
    pub panel_radius: f32,
    /// 子项背景默认色（DSL `item-bg-color` 可覆写）
    pub item_bg: Color,
    /// 子项图标/文字默认色（DSL `item-fg-color` 可覆写）
    pub item_fg: Color,
    /// 子项禁用文字色（DSL `item-disabled-fg-color` 可覆写）
    pub item_disabled_fg: Color,
    /// 子项悬停覆盖色（DSL `item-hover-bg-color` 可覆写）
    pub item_hover_bg: Color,
    /// 数据子项
    items: Vec<SpeedDialItem>,
    /// 当前是否展开
    is_open: bool,
    /// 当前悬停子项索引
    hovered_item_index: Option<usize>,
    /// 所在 ScrollView 的滚动偏移（顶层为 0）：Overlay 以屏幕坐标渲染/命中，需减去该偏移
    pub scroll_offset: f32,
    /// 与 overlay render_fn 共享的悬停索引（-1 表示无）
    hovered_item_shared: Arc<AtomicI32>,

    // ========== 拖拽/点击手势态（浮层 FAB：按下触发器区分「轻点展开」与「拖动移动」）==========
    /// 是否已越过阈值、正在拖拽移动 FAB
    pub is_dragging: bool,
    /// 按下落在触发器上、尚未判定是点击还是拖动的中间态
    pub drag_pending: bool,
    /// 按下点 X（内容坐标，与触发器 x/y 同系）
    press_x: f32,
    /// 按下点 Y（内容坐标）
    press_y: f32,
    /// 按下时 FAB 原点 X（拖动按此 + 位移换算新坐标）
    press_origin_x: f32,
    /// 按下时 FAB 原点 Y
    press_origin_y: f32,
    /// 按下瞬间的展开态（释放判定纯点击时据此开/合）
    press_was_open: bool,
}

/// 按下触发器后的移动阈值（像素）：位移超过此值判定为拖动，否则判定为轻点。
const DRAG_THRESHOLD: f32 = 4.0;

impl SpeedDial {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            is_visible: false,
            x,
            y,
            width,
            height: width,
            icon: "+".to_string(),
            bg_color: Color::rgb(33, 150, 243),
            icon_color: Color::rgb(255, 255, 255),
            direction: SpeedDialDirection::Up,
            arrangement: SpeedDialArrangement::Linear,
            item_shape: SpeedDialItemShape::Circle,
            item_size: 40.0,
            item_width: 110.0,
            spacing: 12.0,
            show_panel_bg: false,
            panel_bg_color: Color::rgba(255, 255, 255, 240),
            panel_radius: 16.0,
            item_bg: Color::rgb(250, 250, 250),
            item_fg: Color::rgb(48, 49, 51),
            item_disabled_fg: Color::rgb(192, 196, 199),
            item_hover_bg: Color::rgb(225, 236, 250),

            items: Vec::new(),
            is_open: false,
            hovered_item_index: None,
            scroll_offset: 0.0,
            hovered_item_shared: Arc::new(AtomicI32::new(-1)),
            is_dragging: false,
            drag_pending: false,
            press_x: 0.0,
            press_y: 0.0,
            press_origin_x: 0.0,
            press_origin_y: 0.0,
            press_was_open: false,
        }
    }

    pub fn add_item(&mut self, item: SpeedDialItem) {
        self.items.push(item);
    }

    pub fn set_items(&mut self, items: Vec<SpeedDialItem>) {
        self.items = items;
    }

    pub fn items(&self) -> &[SpeedDialItem] {
        &self.items
    }

    /// 当前是否展开（供 registry 判定点击外部时收起）
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn open(&mut self) {
        self.is_open = true;
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.hovered_item_index = None;
        self.hovered_item_shared.store(-1, Ordering::Relaxed);
    }

    /// 是否可见（浮层常驻 Overlay 是否注册）
    pub fn is_visible(&self) -> bool {
        self.is_visible
    }

    /// 显示悬浮按钮（置可见；调用方据此注册常驻 Overlay）
    pub fn show(&mut self) {
        self.is_visible = true;
    }

    /// 隐藏悬浮按钮（收起子菜单并置不可见；调用方据此注销 Overlay）
    pub fn hide(&mut self) {
        self.is_visible = false;
        self.is_dragging = false;
        self.drag_pending = false;
        self.close();
    }

    /// 触发器圆心（内容坐标）
    fn center(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    /// 触发器半径
    fn trigger_radius(&self) -> f32 {
        self.width.min(self.height) / 2.0
    }

    /// 第 index 个子项的盒尺寸 (w, h)
    fn item_box_size(&self, _index: usize) -> (f32, f32) {
        match self.item_shape {
            SpeedDialItemShape::Circle => (self.item_size, self.item_size),
            SpeedDialItemShape::Pill => (self.item_width, self.item_size),
        }
    }

    /// 计算全部子项内容坐标包围盒（左上角 + 宽高）。展开方向相对触发器中心。
    pub fn compute_item_boxes(&self) -> Vec<(f32, f32, f32, f32)> {
        let n = self.items.len();
        if n == 0 {
            return Vec::new();
        }
        let (cx, cy) = self.center();
        let tr = self.trigger_radius();
        let vertical = matches!(self.direction, SpeedDialDirection::Up | SpeedDialDirection::Down);

        // 子项主轴步进：圆=直径，Pill 纵向布局步进用高度、横向步进用宽度
        let (iw0, ih0) = self.item_box_size(0);
        let primary_step = if vertical { ih0 + self.spacing } else { iw0 + self.spacing };
        // 首个子项中心到触发器中心的距离
        let first_dist = tr + self.spacing + (primary_step - self.spacing) / 2.0;

        let mut boxes = Vec::with_capacity(n);
        match self.arrangement {
            SpeedDialArrangement::Linear => {
                for i in 0..n {
                    let (iw, ih) = self.item_box_size(i);
                    let dist = first_dist + i as f32 * primary_step;
                    let (ccx, ccy) = match self.direction {
                        SpeedDialDirection::Up => (cx, cy - dist),
                        SpeedDialDirection::Down => (cx, cy + dist),
                        SpeedDialDirection::Left => (cx - dist, cy),
                        SpeedDialDirection::Right => (cx + dist, cy),
                    };
                    boxes.push((ccx - iw / 2.0, ccy - ih / 2.0, iw, ih));
                }
            }
            SpeedDialArrangement::Grid => {
                // 纵向：2 列沿交叉轴（x）分布，行沿主轴递增；横向：2 行沿交叉轴（y）分布。
                let cross = 2usize;
                let (cw, ch) = self.item_box_size(0);
                let cross_step = if vertical { cw + self.spacing } else { ch + self.spacing };
                for i in 0..n {
                    let (iw, ih) = self.item_box_size(i);
                    let main_idx = i / cross;
                    let cross_idx = i % cross;
                    let cross_offset = (cross_idx as f32 - (cross - 1) as f32 / 2.0) * cross_step;
                    let dist = first_dist + main_idx as f32 * primary_step;
                    let (ccx, ccy) = match self.direction {
                        SpeedDialDirection::Up => (cx + cross_offset, cy - dist),
                        SpeedDialDirection::Down => (cx + cross_offset, cy + dist),
                        SpeedDialDirection::Left => (cx - dist, cy + cross_offset),
                        SpeedDialDirection::Right => (cx + dist, cy + cross_offset),
                    };
                    boxes.push((ccx - iw / 2.0, ccy - ih / 2.0, iw, ih));
                }
            }
        }
        boxes
    }

    /// 子菜单整体包围盒（含面板内边距），内容坐标。无子项返回 None。
    pub fn panel_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let boxes = self.compute_item_boxes();
        if boxes.is_empty() {
            return None;
        }
        let pad = if self.show_panel_bg { 10.0 } else { 4.0 };
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        for (bx, by, bw, bh) in &boxes {
            min_x = min_x.min(*bx);
            min_y = min_y.min(*by);
            max_x = max_x.max(*bx + bw);
            max_y = max_y.max(*by + bh);
        }
        Some((min_x - pad, min_y - pad, (max_x - min_x) + pad * 2.0, (max_y - min_y) + pad * 2.0))
    }

    /// 命中子项索引（内容坐标）
    fn hit_item(&self, mx: f32, my: f32) -> Option<usize> {
        for (i, (bx, by, bw, bh)) in self.compute_item_boxes().iter().enumerate() {
            if mx >= *bx && mx <= *bx + bw && my >= *by && my <= *by + bh {
                return Some(i);
            }
        }
        None
    }

    /// 命中触发器（内容坐标，圆形）
    fn hit_trigger(&self, mx: f32, my: f32) -> bool {
        let (cx, cy) = self.center();
        let tr = self.trigger_radius();
        let dx = mx - cx;
        let dy = my - cy;
        dx * dx + dy * dy <= tr * tr
    }

    /// 处理鼠标按下（`mx/my` 为内容坐标）。触发器命中进入「点击/拖动」待判定态（不立即开合），
    /// 面板/子项命中即时处理。返回供 registry 决定 Overlay 注册/事件派发的动作。
    pub fn handle_press(&mut self, mx: f32, my: f32, source_id: u64) -> SpeedDialPressAction {
        // 1. 触发器命中：登记按下点，进入待判定态，交由 handle_drag/release 区分点击与拖动
        if self.hit_trigger(mx, my) {
            self.drag_pending = true;
            self.is_dragging = false;
            self.press_x = mx;
            self.press_y = my;
            self.press_origin_x = self.x;
            self.press_origin_y = self.y;
            self.press_was_open = self.is_open;
            return SpeedDialPressAction::StartDrag;
        }

        // 2. 展开态：点中子项/面板内空白即时处理（点即响应，不作为拖动候选）
        if self.is_open {
            if let Some(i) = self.hit_item(mx, my) {
                let item = &self.items[i];
                if !item.enabled {
                    // 禁用项：保持展开，重注册刷新悬停
                    return SpeedDialPressAction::Expand(self.create_overlay_entry(source_id));
                }
                let handler = item.click_handler.clone();
                self.close();
                return SpeedDialPressAction::CollapseWith(handler);
            }
            // 面板内空白（非触发器、非子项）→ 收起
            self.close();
            return SpeedDialPressAction::CollapseWith(None);
        }

        // 3. 未展开且未命中触发器
        SpeedDialPressAction::Ignored
    }

    /// 处理拖动移动（`mx/my` 为内容坐标）。越过阈值由待判定态转为拖拽；拖拽态下按按下点平移 FAB。
    /// 返回 `true` 表示位置发生变化（调用方据此重注册 Overlay）。
    pub fn handle_drag(&mut self, mx: f32, my: f32) -> bool {
        if !(self.drag_pending || self.is_dragging) {
            return false;
        }
        if !self.is_dragging {
            let dx = mx - self.press_x;
            let dy = my - self.press_y;
            if dx * dx + dy * dy > DRAG_THRESHOLD * DRAG_THRESHOLD {
                self.is_dragging = true;
                self.drag_pending = false;
            } else {
                return false;
            }
        }
        let nx = self.press_origin_x + (mx - self.press_x);
        let ny = self.press_origin_y + (my - self.press_y);
        let changed = (nx - self.x).abs() > 0.5 || (ny - self.y).abs() > 0.5;
        if changed {
            self.x = nx;
            self.y = ny;
        }
        changed
    }

    /// 结束拖拽：复位拖拽态，并把 FAB 夹回窗口可视范围（`win_w/win_h` 为窗口逻辑尺寸）。
    /// 返回 `true` 表示位置被夹取而发生变化（调用方据此重注册 Overlay）。
    pub fn end_drag(&mut self, win_w: f32, win_h: f32) -> bool {
        self.is_dragging = false;
        self.drag_pending = false;
        if win_w <= 0.0 || win_h <= 0.0 {
            return false;
        }
        let max_x = (win_w - self.width).max(0.0);
        let max_y = (win_h - self.height).max(0.0);
        let cx = self.x.clamp(0.0, max_x);
        let cy = self.y.clamp(0.0, max_y);
        if (cx - self.x).abs() > 0.5 || (cy - self.y).abs() > 0.5 {
            self.x = cx;
            self.y = cy;
            return true;
        }
        false
    }

    /// 释放时判定为「纯点击」（未拖动）：按按下瞬间的展开态开/合菜单，返回对应 Overlay 动作。
    /// 复位待判定态。
    pub fn release_toggle(&mut self, source_id: u64) -> SpeedDialPressAction {
        self.drag_pending = false;
        self.is_dragging = false;
        if self.press_was_open {
            self.close();
            return SpeedDialPressAction::CollapseWith(None);
        }
        if !self.items.is_empty() {
            self.open();
            return SpeedDialPressAction::Expand(self.create_overlay_entry(source_id));
        }
        SpeedDialPressAction::Ignored
    }

    /// 是否有进行中的按下/拖拽手势（供 registry 判定是否进入拖拽分发）。
    pub fn is_gesturing(&self) -> bool {
        self.drag_pending || self.is_dragging
    }

    /// 处理鼠标移动（`mx/my` 为屏幕坐标），更新子项悬停索引。返回 (基础层变化, 面板变化)。
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) -> (bool, bool) {
        if !self.is_open {
            return (false, false);
        }
        let content_x = mx;
        let content_y = my + self.scroll_offset;
        let nh = self.hit_item(content_x, content_y);
        if nh != self.hovered_item_index {
            self.hovered_item_index = nh;
            self.hovered_item_shared
                .store(nh.map(|i| i as i32).unwrap_or(-1), Ordering::Relaxed);
            return (false, true);
        }
        (false, false)
    }

    /// 创建子菜单 Overlay 条目（展开时调用），source_id 为组件在 registry 中的 id。
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let so = self.scroll_offset;
        // 浮层常驻：收起态仅画触发器，展开态才画子项盒与面板包围盒。
        // 内容坐标 → 屏幕坐标（减去滚动偏移），子项盒与面板包围盒均转换。
        let is_open = self.is_open;
        let boxes: Vec<(f32, f32, f32, f32)> = if is_open {
            self.compute_item_boxes()
                .into_iter()
                .map(|(bx, by, bw, bh)| (bx, by - so, bw, bh))
                .collect()
        } else {
            Vec::new()
        };
        let panel: Option<(f32, f32, f32, f32)> = if is_open {
            self.panel_bounds().map(|(px, py, pw, ph)| (px, py - so, pw, ph))
        } else {
            None
        };
        let items = if is_open { self.items.clone() } else { Vec::new() };
        let (tw, th) = (self.item_size, self.item_width);
        let shape = self.item_shape;
        let show_panel_bg = self.show_panel_bg;
        let panel_bg = self.panel_bg_color.clone();
        let panel_radius = self.panel_radius;
        let item_bg = self.item_bg.clone();
        let item_fg = self.item_fg.clone();
        let item_disabled_fg = self.item_disabled_fg.clone();
        let item_hover_bg = self.item_hover_bg.clone();
        let hovered_item_shared = Arc::clone(&self.hovered_item_shared);

        // 触发器屏幕矩形（用于 click_fn 判定点击触发器区）
        let (tbx, tby, tbw, tbh) = (self.x, self.y - so, self.width, self.height);
        let tcenter = (self.x + self.width / 2.0, self.y - so + self.height / 2.0);
        let tr = self.trigger_radius();
        // 触发器渲染数据（本体即浮层，常驻 Overlay 顶部绘制）
        let trigger_bg = self.bg_color.clone();
        let trigger_fg = self.icon_color.clone();
        let trigger_icon = self.icon.clone();

        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let hovered = {
                let v = hovered_item_shared.load(Ordering::Relaxed);
                if v >= 0 {
                    Some(v as usize)
                } else {
                    None
                }
            };
            // 触发器：底圆 + 图标字形（展开态字形用「×」暗示收起）
            let tcircle = Circle::new(tcenter.0, tcenter.1, tr);
            let tattr_bg = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(trigger_bg.clone())));
            render.draw_shape(Shape::Circle(ShapeAttr(tcircle, tattr_bg)));
            // 触发器：底圆 + 图标。默认「+」与展开态「×」用矢量线条绘制（线宽均匀、真居中），
            // 文本字形「+/×」在不同字号下基线偏移明显、笔画单薄，视觉上显得不居中不好看。
            // 自定义 icon 字符串（emoji/符号）仍走文本字形路径。
            if is_open || trigger_icon.is_empty() || trigger_icon == "+" {
                // 展开态恒画矢量「×」（暗示收起），收起态默认图标画矢量「+」
                let hl = tr * 0.45; // 笔画半长：总跨度约 0.9 倍半径，圆内留白均衡
                let lw = (tr * 0.16).max(2.0);
                let fg = &trigger_fg;
                let mk = |x1: f32, y1: f32, x2: f32, y2: f32| {
                    let l = Line {
                        p1: Point::new(x1.round() as i32, y1.round() as i32),
                        p2: Point::new(x2.round() as i32, y2.round() as i32),
                        width: lw,
                        color: fg.clone(),
                    };
                    let attr = DrawAttr::new().stroke_attr(
                        StrokeAttr::new()
                            .line_width(lw.round().max(1.0) as u32)
                            .color_style(ColorStyle::Color(fg.clone())),
                    );
                    Shape::Line(ShapeAttr(l, attr))
                };
                if is_open {
                    render.draw_shape(mk(tcenter.0 - hl, tcenter.1 - hl, tcenter.0 + hl, tcenter.1 + hl));
                    render.draw_shape(mk(tcenter.0 + hl, tcenter.1 - hl, tcenter.0 - hl, tcenter.1 + hl));
                } else {
                    render.draw_shape(mk(tcenter.0 - hl, tcenter.1, tcenter.0 + hl, tcenter.1));
                    render.draw_shape(mk(tcenter.0, tcenter.1 - hl, tcenter.0, tcenter.1 + hl));
                }
            } else {
                let tfs = (tr * 0.9).min(24.0);
                let gw = render.get_text_width(&trigger_icon, tfs);
                let tgx = tcenter.0 - gw / 2.0;
                let tgy = tcenter.1 - tfs / 2.0;
                let ttext = Text::new(tgx as i32, tgy as i32, trigger_icon.clone())
                    .with_font(Font::new("Microsoft YaHei".to_string(), tfs));
                let tattr_fg = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(trigger_fg.clone())));
                render.draw_shape(Shape::Text(ShapeAttr(ttext, tattr_fg)));
            }
            // 背景面板（可选）
            if show_panel_bg {
                if let Some((px, py, pw, ph)) = panel {
                    let rect = Rectangle::new_with_radius(
                        px as i32,
                        py as i32,
                        pw as i32,
                        ph as i32,
                        Radius::new_with_same(Unit::Px(panel_radius as i32)),
                    );
                    let attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(panel_bg.clone())));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
                }
            }

            for (i, item) in items.iter().enumerate() {
                let (bx, by, bw, bh) = match boxes.get(i) {
                    Some(b) => *b,
                    None => continue,
                };
                let is_hover = hovered == Some(i);
                let base_bg = item
                    .background_color
                    .clone()
                    .unwrap_or_else(|| item_bg.clone());
                let fill = if is_hover { item_hover_bg.clone() } else { base_bg };

                let fg = if item.enabled {
                    item_fg.clone()
                } else {
                    item_disabled_fg.clone()
                };

                match shape {
                    SpeedDialItemShape::Circle => {
                        let ccx = bx + bw / 2.0;
                        let ccy = by + bh / 2.0;
                        let circle = Circle::new(ccx, ccy, bw / 2.0);
                        let attr = DrawAttr::new()
                            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill)));
                        render.draw_shape(Shape::Circle(ShapeAttr(circle, attr)));
                        if let Some(icon) = &item.icon {
                            let fs = (bw * 0.5).min(22.0);
                            let iw = render.get_text_width(icon, fs);
                            let tx = ccx - iw / 2.0;
                            let ty = ccy - fs / 2.0;
                            let t = Text::new(tx as i32, ty as i32, icon.clone())
                                .with_font(Font::new("Microsoft YaHei".to_string(), fs));
                            let tattr = DrawAttr::new()
                                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg)));
                            render.draw_shape(Shape::Text(ShapeAttr(t, tattr)));
                        }
                    }
                    SpeedDialItemShape::Pill => {
                        let rect = Rectangle::new_with_radius(
                            bx as i32,
                            by as i32,
                            bw as i32,
                            bh as i32,
                            Radius::new_with_same(Unit::Px((bh / 2.0) as i32)),
                        );
                        let attr = DrawAttr::new()
                            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill)));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
                        let fs = (bh * 0.5).min(16.0);
                        let mut cursor = bx + 12.0;
                        if let Some(icon) = &item.icon {
                            let t = Text::new(
                                cursor as i32,
                                (by + (bh - fs) / 2.0) as i32,
                                icon.clone(),
                            )
                            .with_font(Font::new("Microsoft YaHei".to_string(), fs));
                            let tattr = DrawAttr::new()
                                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg.clone())));
                            render.draw_shape(Shape::Text(ShapeAttr(t, tattr)));
                            cursor += render.get_text_width(icon, fs) + 8.0;
                        }
                        if !item.label.is_empty() {
                            let t = Text::new(
                                cursor as i32,
                                (by + (bh - fs) / 2.0) as i32,
                                item.label.clone(),
                            )
                            .with_font(Font::new("Microsoft YaHei".to_string(), fs));
                            let tattr = DrawAttr::new()
                                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg)));
                            render.draw_shape(Shape::Text(ShapeAttr(t, tattr)));
                        }
                    }
                }
            }
            let _ = (tw, th);
        });

        // click_fn：命中子项面板区或触发器区视为浮层内（回到 handle_click 处理），
        // 其余放行穿透到底层（点外收起由 2.7 分支兜底）。
        let click_panel = panel;
        let click_fn: OverlayClickFn = Box::new(move |mx: f32, my: f32| -> bool {
            if let Some((px, py, pw, ph)) = click_panel {
                if mx >= px && mx <= px + pw && my >= py && my <= py + ph {
                    return true;
                }
            }
            // 触发器圆形区
            let dx = mx - tcenter.0;
            let dy = my - tcenter.1;
            let in_trigger = dx * dx + dy * dy <= tr * tr;
            let in_trigger_box =
                mx >= tbx && mx <= tbx + tbw && my >= tby && my <= tby + tbh;
            in_trigger || in_trigger_box
        });

        // bounds 覆盖面板 + 触发器并集，供脏渲染判定重叠
        let bounds = match panel {
            Some((px, py, pw, ph)) => {
                let x0 = px.min(tbx);
                let y0 = py.min(tby);
                let x1 = (px + pw).max(tbx + tbw);
                let y1 = (py + ph).max(tby + tbh);
                (x0, y0, x1 - x0, y1 - y0)
            }
            None => (tbx, tby, tbw, tbh),
        };

        OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds,
        }
    }
}

impl Clickable for SpeedDial {
    fn on_click(&mut self) {}
    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Widget for SpeedDial {
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }
    fn render(&self, _render: &mut dyn Render) {
        // 浮层组件：主体不渲染，触发器与子菜单全部通过常驻 Overlay 的 render_fn 绘制。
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

    fn is_interactive(&self) -> bool {
        true
    }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }

    // ===== 浮层宿主统一钩子 =====
    //
    // 原 `get_all_speed_dial_states` / `restore_speed_dial_states` 手写快照对已并入本钩子：
    // 此前只覆盖具名实例（显隐门面按 name 寻址），无名实例静默漏掉；统一走 widget id 后全覆盖。

    fn overlay_host_state(&self) -> Option<crate::component::widget::widget_trait::OverlayHostState> {
        Some(crate::component::widget::widget_trait::OverlayHostState {
            kind: "SpeedDial",
            is_visible: self.is_visible,
            x: self.x,
            y: self.y,
            dragged: false,
        })
    }

    fn apply_overlay_host_state(&mut self, state: &crate::component::widget::widget_trait::OverlayHostState) {
        self.x = state.x;
        self.y = state.y;
        self.is_visible = state.is_visible;
    }

    fn show_host_create_overlay(&mut self, id: u64, _win_w: f32, _win_h: f32) -> Option<OverlayEntry> {
        self.show();
        Some(self.create_overlay_entry(id))
    }

    fn hide_host(&mut self) -> bool {
        self.hide();
        true
    }

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        // `visible` 已声明 `{{}}` 绑定的不认领（同款判据，详见 dialog.rs 同名覆写）
        if bound_attrs.iter().any(|a| a == "visible") {
            return None;
        }
        self.overlay_host_state()
            .map(|s| Box::new(s) as crate::component::widget::widget_trait::RuntimeState)
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        if let Some(h) = state.downcast_ref::<crate::component::widget::widget_trait::OverlayHostState>() {
            self.apply_overlay_host_state(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 内容坐标：FAB 位于 (100,100)、宽高 56 → 圆心 (128,128)、触发半径 28。
    fn dial_with_items() -> SpeedDial {
        let mut d = SpeedDial::new(100.0, 100.0, 56.0);
        d.set_items(vec![
            SpeedDialItem::new("a").with_click_handler("on_a"),
            SpeedDialItem::new("b"),
        ]);
        d
    }

    /// 轻点触发器：按下登记待判定态进入 StartDrag，释放（未越过阈值）判定为纯点击 → 展开。
    #[test]
    fn tap_trigger_expands() {
        let mut d = dial_with_items();
        let a = d.handle_press(128.0, 128.0, 1);
        assert!(matches!(a, SpeedDialPressAction::StartDrag));
        assert!(d.drag_pending && !d.is_dragging);
        assert!(!d.is_open);
        let r = d.release_toggle(1);
        assert!(matches!(r, SpeedDialPressAction::Expand(_)));
        assert!(d.is_open);
        assert!(!d.drag_pending && !d.is_dragging);
    }

    /// 越过阈值：拖动平移 FAB 本体（位置 = 按下原点 + 位移），且拖动不触发展开。
    #[test]
    fn drag_moves_fab() {
        let mut d = dial_with_items();
        let _ = d.handle_press(128.0, 128.0, 1);
        // 向右移动 20px（> DRAG_THRESHOLD=4）
        assert!(d.handle_drag(148.0, 128.0));
        assert!(d.is_dragging && !d.drag_pending);
        assert!((d.x - 120.0).abs() < 0.01); // 100 + 20
        assert!((d.y - 100.0).abs() < 0.01);
        assert!(!d.is_open);
    }

    /// 未越过阈值的微小移动仍视为轻点候选：handle_drag 返回 false，释放后正常展开。
    #[test]
    fn below_threshold_still_taps() {
        let mut d = dial_with_items();
        let _ = d.handle_press(128.0, 128.0, 1);
        assert!(!d.handle_drag(130.0, 128.0)); // 位移 2 < 4
        assert!(d.drag_pending && !d.is_dragging);
        let r = d.release_toggle(1);
        assert!(matches!(r, SpeedDialPressAction::Expand(_)));
    }

    /// end_drag 复位手势态并把 FAB 夹回窗口可视范围（width=56 → max_x = 800-56 = 744）。
    #[test]
    fn end_drag_clamps_into_window() {
        let mut d = dial_with_items();
        let _ = d.handle_press(128.0, 128.0, 1);
        assert!(d.handle_drag(128.0 + 5000.0, 128.0)); // 远超窗口
        assert!(d.is_dragging);
        let changed = d.end_drag(800.0, 600.0);
        assert!(changed);
        assert!(!d.is_dragging && !d.drag_pending);
        assert!((d.x - 744.0).abs() < 0.01);
    }

    /// 展开态点选启用子项 → CollapseWith(Some(handler))，并收起菜单。
    #[test]
    fn select_enabled_item_collapses_with_handler() {
        let mut d = dial_with_items();
        d.open();
        let boxes = d.compute_item_boxes();
        let (bx, by, bw, bh) = boxes[0];
        let a = d.handle_press(bx + bw / 2.0, by + bh / 2.0, 1);
        match a {
            SpeedDialPressAction::CollapseWith(Some(h)) => assert_eq!(h, "on_a"),
            _ => panic!("expected CollapseWith(Some(handler))"),
        }
        assert!(!d.is_open);
    }
}
