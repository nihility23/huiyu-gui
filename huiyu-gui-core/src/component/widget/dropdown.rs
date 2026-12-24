//! 下拉菜单组件。
//!
//! 触发器（按钮外观）+ 浮层菜单面板，菜单项点击后派发 `@command` 事件并携带该项的
//! `command` 标识值。与 Select 同款按需 Overlay 路径（展开时注册、收起时注销）。
//!
//! **一期边界**（Roadmap）：
//! - 不做级联子菜单（`ContextMenuItem.children` 虽可递归，Dropdown 一期不消费）
//! - 不做自定义触发器插槽（触发器固定为 Button 外观：`label` + `icon` + 箭头 `▼`）
//! - 不做 Checkbox / Radio 菜单项（`MenuItemType` 有变体但一期只消费 Normal + Separator）
//! - 不做动画过渡（面板展开/收起为即时显隐）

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

use crate::common::time_compat::Instant;
use crate::component::widget::context_menu::ContextMenuItem;
use crate::component::widget::widget_trait::Widget;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

/// 触发方式
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DropdownTrigger {
    /// 点击触发（默认）
    Click,
    /// 悬停触发
    Hover,
}

impl Default for DropdownTrigger {
    fn default() -> Self {
        Self::Click
    }
}

impl DropdownTrigger {
    /// 从 DSL 字符串解析触发方式
    pub fn from_str(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "hover" => Self::Hover,
            _ => Self::Click,
        }
    }
}

/// 弹出方位
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DropdownPlacement {
    Bottom,
    BottomStart,
    BottomEnd,
    Top,
    TopStart,
    TopEnd,
}

impl Default for DropdownPlacement {
    fn default() -> Self {
        Self::Bottom
    }
}

impl DropdownPlacement {
    /// 从 DSL 字符串解析弹出方位
    pub fn from_str(s: &str) -> Self {
        match s.trim().to_lowercase().replace('_', "-").as_str() {
            "bottom-start" => Self::BottomStart,
            "bottom-end" => Self::BottomEnd,
            "top" => Self::Top,
            "top-start" => Self::TopStart,
            "top-end" => Self::TopEnd,
            _ => Self::Bottom,
        }
    }
}

/// 尺寸预设
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DropdownSize {
    Large,
    Default,
    Small,
}

impl Default for DropdownSize {
    fn default() -> Self {
        Self::Default
    }
}

impl DropdownSize {
    /// 从 DSL 字符串解析尺寸
    pub fn from_str(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "large" => Self::Large,
            "small" => Self::Small,
            _ => Self::Default,
        }
    }

    /// 按钮高度
    pub fn height(&self) -> f32 {
        match self {
            Self::Large => 40.0,
            Self::Small => 24.0,
            Self::Default => 32.0,
        }
    }

    /// 字号
    pub fn font_size(&self) -> f32 {
        match self {
            Self::Large => 16.0,
            Self::Small => 12.0,
            Self::Default => 14.0,
        }
    }

    /// 圆角
    pub fn border_radius(&self) -> f32 {
        4.0
    }
}

/// 下拉菜单组件。
///
/// 触发器为内建 Button 外观（`label` + `icon` + 箭头 `▼`），点击/悬停后弹出菜单面板。
/// 菜单项数据复用 [`ContextMenuItem`]（与 ContextMenu / SpeedDial 同一数据结构）。
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Dropdown {
    // ===== 几何 =====
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    // ===== DSL 属性（参与 BindableWidget 绑定）=====
    /// DSL 名称标识（`name: xxx`），供按名 show/hide/toggle（全局 API 门控）
    pub name: String,
    /// 触发方式：`click`（默认）/ `hover`
    #[bind("trigger")]
    pub trigger_mode: String,
    /// 弹出方位：`bottom`（默认）/ `bottom-start` / `bottom-end` / `top` / `top-start` / `top-end`
    pub placement: String,
    /// 点击菜单项后是否自动收起面板（默认 `true`）
    #[bind("hide-on-click")]
    pub hide_on_click: bool,
    /// 是否为分割按钮模式（默认 `false`）：左侧主按钮区域 + 右侧箭头区域
    pub split: bool,
    /// 整体禁用
    #[bind("disabled")]
    pub is_disabled: bool,
    /// 尺寸预设：`large` / `default`（默认）/ `small`
    pub size: String,
    /// 触发按钮图标字形（emoji / unicode 符号）
    pub icon: Option<String>,
    /// 触发按钮文本
    pub label: String,
    /// 是否绘制内置触发器（默认 `true`）。设为 `false` 时仅作为菜单定位/事件宿主，
    /// 背景、边框、图标、文字与箭头均不绘制；展开后的菜单面板仍正常显示。
    pub show_trigger: bool,

    // ===== 内部态（跳过 BindableWidget 绑定）=====
    /// 菜单项数据（复用 ContextMenuItem，由工厂臂 `collect_dropdown_items` 解析子节点填充）
    #[bind(skip)]
    pub items: Vec<ContextMenuItem>,
    /// 当前是否展开（面板是否可见）
    #[bind(skip)]
    pub is_expanded: bool,
    /// 触发器是否处于 hover 态
    #[bind(skip)]
    pub is_hovered: bool,
    /// 所在 ScrollView 的滚动偏移（由 ScrollView 在点击时写入）。
    /// Overlay 层以屏幕坐标渲染/命中，故面板 y 需减去该偏移换算回屏幕坐标。
    /// 顶层 Dropdown 该值为 0。
    #[bind(skip)]
    pub scroll_offset: f32,
    /// 面板内部滚动偏移（项数超过 [`Dropdown::MAX_DROPDOWN_ROWS`] 时才有意义）。
    /// 绘制与命中**共用**本值（旧实现绘制侧用全量内容高、命中侧用钳制高，
    /// 第 9 项起「画得出来点不进去」）。
    #[bind(skip)]
    pub panel_scroll: f32,
    /// 视口逻辑尺寸 `(宽, 高)`，由注册表在鼠标链上注入（口径同 `ScrollView::viewport_width`）。
    /// `(0, 0)` = 未注入 ⇒ 面板几何退回一期行为（不翻转、不夹取），既有单测逐字不变。
    #[bind(skip)]
    pub viewport: (f32, f32),
    /// 是否处于 pressed 态（点击后锁定）
    #[bind(skip)]
    is_pressed: bool,
    /// 与 overlay render_fn 共享的 hovered_index（-1 表示 None）
    hovered_index_shared: Arc<AtomicI32>,
    /// 与 overlay render_fn 共享的面板滚动偏移（存 `panel_scroll × 100`，与 Select 同编码）。
    /// 用原子而非重注册：滚一轮不必把 Overlay 条目推倒重建。
    #[bind(skip)]
    panel_scroll_shared: Arc<AtomicI32>,
    /// 待派发的 `@command` 值（点击菜单项后登记，由事件派发层取出）
    #[bind(skip)]
    pub pending_command: Option<String>,
    /// 待派发的 `@visible-change` 值（展开/收起时登记）
    #[bind(skip)]
    pub pending_visible_change: Option<bool>,
    /// hover 触发模式的防抖时间戳：记录鼠标进入/离开触发器的时刻
    #[bind(skip)]
    hover_debounce_start: Option<Instant>,
    /// hover 防抖待执行动作：`true` = 展开，`false` = 收起
    #[bind(skip)]
    hover_pending_action: Option<bool>,
}

impl Dropdown {
    /// 菜单面板最多同时显示的选项行数，超出则钳制高度并启用内部滚动
    pub const MAX_DROPDOWN_ROWS: usize = 8;
    /// 菜单项行高（与 ContextMenu 共用常量）
    pub const ITEM_H: f32 = 32.0;
    /// 分割线行高
    pub const SEP_H: f32 = 9.0;
    /// 面板内边距（上下）
    pub const PANEL_PAD_Y: f32 = 4.0;
    /// 面板圆角
    pub const PANEL_RADIUS: f32 = 4.0;
    /// 箭头字符
    pub const ARROW_CHAR: &'static str = "▼";
    /// 贴屏夹取时面板与视口边缘保留的边距（逻辑像素，与 `ContextMenu::show_menu_at` 同口径）
    pub const VIEWPORT_MARGIN: f32 = 4.0;

    /// 创建一个新的下拉菜单组件
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            name: String::new(),
            trigger_mode: "click".to_string(),
            placement: "bottom".to_string(),
            hide_on_click: true,
            split: false,
            is_disabled: false,
            size: "default".to_string(),
            icon: None,
            label: String::new(),
            show_trigger: true,
            items: Vec::new(),
            is_expanded: false,
            is_hovered: false,
            scroll_offset: 0.0,
            panel_scroll: 0.0,
            viewport: (0.0, 0.0),
            is_pressed: false,
            hovered_index_shared: Arc::new(AtomicI32::new(-1)),
            panel_scroll_shared: Arc::new(AtomicI32::new(0)),
            pending_command: None,
            pending_visible_change: None,
            hover_debounce_start: None,
            hover_pending_action: None,
        }
    }

    // ===== 解析后的枚举访问器 =====

    /// 解析后的触发方式
    pub fn trigger(&self) -> DropdownTrigger {
        DropdownTrigger::from_str(&self.trigger_mode)
    }

    /// 解析后的弹出方位
    pub fn placement_enum(&self) -> DropdownPlacement {
        DropdownPlacement::from_str(&self.placement)
    }

    /// 解析后的尺寸预设
    pub fn size_enum(&self) -> DropdownSize {
        DropdownSize::from_str(&self.size)
    }

    // ===== 子项管理 =====

    /// 添加一个菜单项
    pub fn add_item(&mut self, item: ContextMenuItem) {
        self.items.push(item);
    }

    /// 整体替换菜单项
    pub fn set_items(&mut self, items: Vec<ContextMenuItem>) {
        self.items = items;
    }

    /// 添加一个分割线
    pub fn add_separator(&mut self) {
        self.items.push(ContextMenuItem::separator());
    }

    /// 菜单项数量
    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    // ===== 展开/收起控制 =====

    /// 展开面板
    pub fn show(&mut self) {
        if self.is_disabled || self.items.is_empty() {
            return;
        }
        if !self.is_expanded {
            // 每次展开回到顶部（与 Select 展开时清滚动同口径）：上次的滚动位置不该跨次沿用，
            // 否则首帧绘制与命中都带旧偏移，用户看到的是「凭空中段列表」。
            self.panel_scroll = 0.0;
            self.panel_scroll_shared.store(0, Ordering::Relaxed);
            self.is_expanded = true;
            self.pending_visible_change = Some(true);
        }
    }

    /// 收起面板
    pub fn hide(&mut self) {
        if self.is_expanded {
            self.is_expanded = false;
            self.pending_visible_change = Some(false);
            self.hovered_index_shared.store(-1, Ordering::Relaxed);
        }
    }

    /// 切换面板显隐
    pub fn toggle(&mut self) {
        if self.is_expanded {
            self.hide();
        } else {
            self.show();
        }
    }

    /// 当前是否展开
    pub fn is_expanded(&self) -> bool {
        self.is_expanded
    }

    // ===== 待派发事件 =====

    /// 取出待派发的 `@command` 值（取走后清空）
    pub fn take_pending_command(&mut self) -> Option<String> {
        self.pending_command.take()
    }

    /// 取出待派发的 `@visible-change` 值（取走后清空）
    pub fn take_pending_visible_change(&mut self) -> Option<bool> {
        self.pending_visible_change.take()
    }

    // ===== 面板几何 =====

    /// 面板内容高度（所有项行高之和）
    pub fn panel_content_height(&self) -> f32 {
        self.items.iter().map(|it| {
            if it.separator { Self::SEP_H } else { Self::ITEM_H }
        }).sum()
    }

    /// 面板可见高度（超过 MAX_DROPDOWN_ROWS 时钳制）
    pub fn panel_visible_height(&self) -> f32 {
        let mut h = 0.0f32;
        let mut count = 0usize;
        for it in &self.items {
            if count >= Self::MAX_DROPDOWN_ROWS {
                break;
            }
            h += if it.separator { Self::SEP_H } else { Self::ITEM_H };
            count += 1;
        }
        h + Self::PANEL_PAD_Y * 2.0
    }

    /// 面板是否需要滚动（内容高度超过钳制后的可见高度）。
    ///
    /// 判据按**高度**而非项数：分割线只占 [`Dropdown::SEP_H`]，8 项 + 若干分割线
    /// 的内容仍可能不超一行；按项数判会画出永远滚不动的滚动条。
    pub fn panel_needs_scroll(&self) -> bool {
        self.panel_scroll_max() > 0.0
    }

    /// 面板完整内容高（含上下内边距，未钳制）。
    pub fn panel_full_height(&self) -> f32 {
        self.panel_content_height() + Self::PANEL_PAD_Y * 2.0
    }

    /// 面板最大可滚动偏移 = 完整内容高 − 钳制后可见高（不为负）。
    pub fn panel_scroll_max(&self) -> f32 {
        (self.panel_full_height() - self.panel_visible_height()).max(0.0)
    }

    /// 把 `panel_scroll` 夹回 `[0, max]` 并同步到共享原子（供 overlay render_fn 读取）。
    ///
    /// 必须在**每次**绘制/命中前调用：项数变化（命令式 `set_items`）或窗口尺寸变化都会让
    /// 旧偏移越界，越界偏移会让面板顶部画空、命中落进不存在的行。
    pub fn clamp_panel_scroll(&mut self) {
        let max = self.panel_scroll_max();
        let clamped = self.panel_scroll.clamp(0.0, max.max(0.0));
        if clamped != self.panel_scroll {
            self.panel_scroll = clamped;
        }
        self.panel_scroll_shared.store((self.panel_scroll * 100.0) as i32, Ordering::Relaxed);
    }

    /// 读取当前面板滚动偏移（已夹取）。
    pub fn panel_scroll_value(&self) -> f32 {
        let max = self.panel_scroll_max();
        self.panel_scroll.clamp(0.0, max.max(0.0))
    }

    /// 滚动面板：`delta > 0` 向下（查看更靠后的项）。返回是否发生位移（供调用方标脏重绘）。
    pub fn scroll_panel_by(&mut self, delta: f32) -> bool {
        let max = self.panel_scroll_max();
        if max <= 0.0 {
            if self.panel_scroll != 0.0 {
                self.panel_scroll = 0.0;
                self.panel_scroll_shared.store(0, Ordering::Relaxed);
            }
            return false;
        }
        let before = self.panel_scroll;
        self.panel_scroll = (self.panel_scroll + delta).clamp(0.0, max);
        self.panel_scroll_shared.store((self.panel_scroll * 100.0) as i32, Ordering::Relaxed);
        (self.panel_scroll - before).abs() > 0.01
    }

    /// 共享的 hovered_index Arc（供 Overlay render_fn 读取）
    pub fn hovered_index_shared(&self) -> &Arc<AtomicI32> {
        &self.hovered_index_shared
    }

    /// 当前面板内高亮项索引快照（-1 = 无）。供注册表判断「本轮移动是否需要重绘 Overlay 层」。
    pub fn hovered_index_snapshot(&self) -> i32 {
        self.hovered_index_shared.load(Ordering::Relaxed)
    }

    /// 光标落在**别的浮层遮挡区之外**（注册表 `has_blocking_overlay` 早退分支）时的悬停复位。
    ///
    /// 那条分支为清基础层 hover 直接 `return`，永远不会走到本组件的 `handle_mouse_move`
    /// ⇒ 移出面板后高亮行会一直黏在最后一项上。此处只做**视觉态**复位：
    /// 面板高亮行归零、触发器 hover 按是否仍在其矩形内重算；**不**驱动 `trigger: "hover"`
    /// 的 150ms 防抖（展开/收起只归正常移动路径）。
    /// 返回 `(基座需重绘, Overlay 需重绘)`。
    pub fn sync_hover_outside_panel(&mut self, mx: f32, my: f32) -> (bool, bool) {
        let in_trigger = !self.is_disabled
            && mx >= self.x
            && mx <= self.x + self.width
            && my >= self.y
            && my <= self.y + self.height;
        let base_changed = self.is_hovered != in_trigger;
        self.is_hovered = in_trigger;
        let panel_changed = self.hovered_index_shared.swap(-1, Ordering::Relaxed) != -1;
        (base_changed, panel_changed)
    }

    /// 触发器按钮区域（主体矩形）
    pub fn trigger_rect(&self) -> (f32, f32, f32, f32) {
        (self.x, self.y, self.width, self.height)
    }

    /// 分割按钮模式下，主按钮区域（左侧）
    pub fn split_main_rect(&self) -> (f32, f32, f32, f32) {
        let arrow_w = self.height * 0.4;
        (self.x, self.y, self.width - arrow_w, self.height)
    }

    /// 分割按钮模式下，箭头区域（右侧）
    pub fn split_arrow_rect(&self) -> (f32, f32, f32, f32) {
        let arrow_w = self.height * 0.4;
        (self.x + self.width - arrow_w, self.y, arrow_w, self.height)
    }

    /// 命中判定：该点是否落在**分割按钮的主按钮区**（收起态派发 `@click` 的唯一判据）。
    ///
    /// 为何要单开一条：`handle_mouse_click` 在主按钮区刻意返回 `false`（不消费、让事件冒泡派发
    /// `@click`），但两条基础层转发腿（注册表主表臂、`ScrollView` 内部件臂）都按「返回值只决定
    /// 是否吞掉」实现，**没有一条真的补派 Click** ⇒ 主按钮点击静默无回调。判据必须与
    /// `handle_mouse_click` 内的分支**同源**（同一对矩形、同一条 `split` 开关），否则两处口径漂移。
    pub fn split_main_hit(&self, mx: f32, my: f32) -> bool {
        if !self.split || self.is_disabled {
            return false;
        }
        let (tx, ty, tw, th) = self.trigger_rect();
        if mx < tx || mx > tx + tw || my < ty || my > ty + th {
            return false;
        }
        let (mx0, my0, mw, mh) = self.split_main_rect();
        mx >= mx0 && mx <= mx0 + mw && my >= my0 && my <= my0 + mh
    }

    /// 面板定位矩形 (x, y, w, h)——按 placement 计算，屏幕坐标（减去 scroll_offset）。
    ///
    /// `viewport` 已注入（宽高均 > 0）时做**贴屏处理**（口径同 `ContextMenu::show_menu_at`
    /// 的 best-effort 翻转夹取）：
    /// - 纵向：`bottom` 系放不下了翻到触发器上方，`top` 系反之；两侧都放不下就夹进可视区；
    /// - 横向：右缘越界则左移，左缘越界则右移，留出 [`Dropdown::VIEWPORT_MARGIN`] 边距。
    ///
    /// 未注入（`(0, 0)`）时逐字退回一期行为（只按 placement 正下/正上对齐，不翻不夹），
    /// 既有单测与「注册表未及注入」的早期帧都不受影响。
    pub fn panel_rect(&self) -> (f32, f32, f32, f32) {
        let pw = self.width;
        let ph = self.panel_visible_height();
        let screen_y = self.y - self.scroll_offset;
        let want_bottom = matches!(
            self.placement_enum(),
            DropdownPlacement::Bottom | DropdownPlacement::BottomStart | DropdownPlacement::BottomEnd
        );

        let mut panel_y = if want_bottom {
            screen_y + self.height + 2.0
        } else {
            screen_y - ph - 2.0
        };

        let (vw, vh) = self.viewport;
        if vh > 0.0 {
            // 首选方位越界 ⇒ 试翻转；翻转后仍越界 ⇒ 夹到可视区内（上下各留边距）
            let flipped = if want_bottom {
                screen_y - ph - 2.0
            } else {
                screen_y + self.height + 2.0
            };
            let overflow = if want_bottom { panel_y + ph > vh } else { panel_y < Self::VIEWPORT_MARGIN };
            if overflow && flipped >= Self::VIEWPORT_MARGIN && flipped + ph <= vh - Self::VIEWPORT_MARGIN {
                panel_y = flipped;
            }
            let y_max = (vh - ph - Self::VIEWPORT_MARGIN).max(Self::VIEWPORT_MARGIN);
            panel_y = panel_y.clamp(Self::VIEWPORT_MARGIN, y_max);
        }

        let mut panel_x = match self.placement_enum() {
            // 面板宽恒等于触发器宽（pw = width），故 end 系只是把右缘对到触发器右缘
            DropdownPlacement::BottomEnd | DropdownPlacement::TopEnd => self.x + self.width - pw,
            _ => self.x,
        };
        if vw > 0.0 {
            if panel_x + pw > vw - Self::VIEWPORT_MARGIN {
                panel_x = (vw - pw - Self::VIEWPORT_MARGIN).max(Self::VIEWPORT_MARGIN);
            }
            if panel_x < Self::VIEWPORT_MARGIN {
                panel_x = Self::VIEWPORT_MARGIN;
            }
        }

        (panel_x, panel_y, pw, ph)
    }

    /// 面板在**内容坐标系**下的矩形（命中/hover 用）。
    ///
    /// [`Dropdown::panel_rect`] 返回的是屏幕坐标（减去 `scroll_offset`，供 Overlay 绘制），
    /// 而注册表与 ScrollView 转发进 `handle_mouse_click/move` 的鼠标 y 已加回 `scroll_offset`
    /// （内容坐标）。两个坐标系必须换算一致，否则 ScrollView 内嵌时面板命中整体偏移
    /// `2 × scroll_offset`（附带修正：旧实现拿屏幕矩形直接做命中）。
    /// 顶层未滚动时 `scroll_offset = 0`，两矩形逐字相同。
    pub fn panel_hit_rect(&self) -> (f32, f32, f32, f32) {
        let (px, py, pw, ph) = self.panel_rect();
        (px, py + self.scroll_offset, pw, ph)
    }

    // ===== Overlay =====

    /// 创建 Overlay 条目（展开时注册，收起时注销）。
    ///
    /// 与 Select 同款按需 Overlay 路径：render_fn 绘制菜单面板（背景 + 边框 + 菜单项 + 高亮 + 滚动条），
    /// click_fn 检测点击是否落在触发器或面板区域内。bounds 覆盖触发器 + 面板的联合矩形，
    /// 确保点击触发器时也能被 Overlay 拦截（避免与基础层双重处理）。
    pub fn create_overlay_entry(&self, source_id: u64) -> crate::component::widget::widget_trait::OverlayEntry {
        let (px, py, pw, ph) = self.panel_rect();
        let items = self.items.clone();
        let hovered_index_shared = Arc::clone(&self.hovered_index_shared);
        let is_expanded = self.is_expanded;
        let sz = self.size_enum();
        let font_size = sz.font_size();
        let panel_radius = Self::PANEL_RADIUS;
        let item_h = Self::ITEM_H;
        let sep_h = Self::SEP_H;
        let pad_y = Self::PANEL_PAD_Y;
        // 面板滚动偏移经共享原子传给 render_fn：绘制与命中读同一个值，
        // 滚一轮不必把 Overlay 条目推倒重建（口径同 Select 的 dropdown_scroll_shared）。
        let panel_scroll_shared = Arc::clone(&self.panel_scroll_shared);
        // 命中侧用的就是钳制后可见高（ph 来自 panel_rect）；绘制侧必须用同一个 ph。
        let hit_h = ph;

        // bounds 覆盖触发器 + 面板的联合矩形（确保触发器点击也被 Overlay 拦截）
        let (tx, ty, tw, th) = self.trigger_rect();
        let bounds_x = tx.min(px);
        let bounds_y = ty.min(py);
        let bounds_r = (tx + tw).max(px + pw);
        let bounds_b = (ty + th).max(py + ph);
        let bounds = (bounds_x, bounds_y, bounds_r - bounds_x, bounds_b - bounds_y);

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                if !is_expanded { return; }

                let theme = crate::theme::get_theme();
                // 完整内容高只用来算滚动条比例；面板**绘制高必须等于命中矩形高**（根因：
                // 旧实现这里另用 items 全量算 vis_h，命中侧却用钳制高，第 9 项起画得出来点不进去）。
                let full_h: f32 = items.iter().map(|it| {
                    if it.separator { sep_h } else { item_h }
                }).sum::<f32>() + pad_y * 2.0;
                let vis_h = hit_h;
                let scroll_max = (full_h - vis_h).max(0.0);
                // 滚动偏移与命中侧同源（同一个共享原子，`× 100` 编码，口径同 Select）
                let scroll = (panel_scroll_shared.load(Ordering::Relaxed) as f32 / 100.0)
                    .clamp(0.0, scroll_max);
                let radius = Radius::new_with_same(Unit::Px(panel_radius as i32));

                // 面板边框（外层）
                let border_color = theme.border_color;
                let outer_rect = Rectangle::new_with_radius(
                    px as i32, py as i32, pw as i32, vis_h as i32, radius,
                );
                let outer_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_attr)));

                // 面板背景（内层）
                let bw = 1.0; // 边框宽度
                let inner_x = px + bw;
                let inner_y = py + bw;
                let inner_w = pw - 2.0 * bw;
                let inner_h = vis_h - 2.0 * bw;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_radius = Radius::new_with_same(Unit::Px((panel_radius - 1.0).max(0.0) as i32));
                    let inner_rect = Rectangle::new_with_radius(
                        inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32, inner_radius,
                    );
                    let inner_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_dropdown_bg)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_attr)));
                }

                // 读取共享的 hovered_index
                let hovered_index = {
                    let val = hovered_index_shared.load(Ordering::Relaxed);
                    if val >= 0 { Some(val as usize) } else { None }
                };

                // 裁剪到面板可见区域
                render.push_clip(px as i32, py as i32, pw as u32, vis_h as u32);

                // 逐项渲染菜单项（首项顶部减去滚动偏移，超出裁剪窗口的行被 push_clip 裁掉）
                let mut item_y = py + pad_y - scroll;
                for (i, item) in items.iter().enumerate() {
                    let h = if item.separator { sep_h } else { item_h };

                    // 跳过完全不在可见窗口内的项
                    if item_y + h < py || item_y > py + vis_h {
                        item_y += h;
                        continue;
                    }

                    if item.separator {
                        // 分割线：绘制 1px 横线
                        let sep_line_y = item_y + sep_h / 2.0;
                        let line = Rectangle::new(
                            (px + 4.0) as i32, sep_line_y as i32,
                            (pw - 8.0) as i32, 1,
                        );
                        let line_attr = DrawAttr::new()
                            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color)));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(line, line_attr)));
                    } else {
                        // hover 高亮背景
                        if Some(i) == hovered_index && item.enabled {
                            let hl_rect = Rectangle::new(
                                (px + bw) as i32, item_y as i32,
                                (pw - 2.0 * bw) as i32, h as i32,
                            );
                            let hl_attr = DrawAttr::new()
                                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover)));
                            render.draw_shape(Shape::Rectangle(ShapeAttr(hl_rect, hl_attr)));
                        }

                        // 菜单项文本
                        let label_color = if !item.enabled {
                            theme.input_fg_disabled
                        } else {
                            theme.select_option_text_color
                        };
                        let text_shape = Text::new(
                            (px + 10.0) as i32,
                            (item_y + (h - font_size) / 2.0) as i32,
                            item.label.clone(),
                        ).with_font(Font::new(theme.font_family.clone(), font_size));
                        let text_attr = DrawAttr::new()
                            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(label_color)));
                        render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_attr)));
                    }

                    item_y += h;
                }

                render.pop_clip();

                // 滚动条：仅当内容超过可见高度时绘制（口径同 Select 下拉，提示还有未显示的菜单项）
                if scroll_max > 0.0 {
                    let sb_w = 6.0;
                    let sb_x = px + pw - sb_w - 2.0;
                    let thumb_h = (vis_h * (vis_h / full_h)).max(16.0);
                    let thumb_y = py + (scroll / scroll_max) * (vis_h - thumb_h);
                    let thumb = Rectangle::new(sb_x as i32, thumb_y as i32, sb_w as i32, thumb_h as i32);
                    let thumb_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(thumb, thumb_attr)));
                }
            });

        // 点击检测回调：检测触发器区域和面板区域
        let trigger_x = self.x;
        let trigger_y = self.y;
        let trigger_w = self.width;
        let trigger_h = self.height;
        let panel_x = px;
        let panel_y = py;
        let panel_w = pw;
        let panel_h = ph;

        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                // 触发器区域
                let in_trigger = mx >= trigger_x && mx <= trigger_x + trigger_w
                    && my >= trigger_y && my <= trigger_y + trigger_h;
                // 面板区域
                let in_panel = mx >= panel_x && mx <= panel_x + panel_w
                    && my >= panel_y && my <= panel_y + panel_h;
                in_trigger || in_panel
            });

        crate::component::widget::widget_trait::OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds,
        }
    }

    // ===== 内部渲染 =====

    /// 渲染触发器按钮主体（不含面板）
    fn render_trigger(&self, render: &mut dyn Render) {
        let sz = self.size_enum();
        let radius = sz.border_radius();
        let font_size = sz.font_size();
        let theme = crate::theme::get_theme();

        // 背景色：禁用 → 主题禁用底；pressed → 主题按下底；hover/expanded → 主题悬停底；正常 → 主题正常底
        let bg_color = if self.is_disabled {
            theme.button_bg_disabled
        } else if self.is_pressed {
            theme.button_bg_pressed
        } else if self.is_hovered || self.is_expanded {
            theme.button_bg_hover
        } else {
            theme.button_bg_normal
        };

        // 边框色：禁用 → 主题禁用边；hover/expanded → 主题悬停边；正常 → 主题正常边
        let border_color = if self.is_disabled {
            theme.button_border_disabled
        } else if self.is_hovered || self.is_expanded {
            theme.button_border_hover
        } else {
            theme.button_border_normal
        };

        // 绘制圆角按钮背景 + 边框（一次绘制，与 Button 同构）
        let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
        let button_rect = Rectangle::new_with_radius(
            self.x as i32, self.y as i32,
            self.width as i32, self.height as i32,
            rounded_radius,
        );
        let border_width = 1u32;
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)))
            .stroke_attr(StrokeAttr::new().line_width(border_width).color_style(ColorStyle::Color(border_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(button_rect, draw_attr)));

        // 分割按钮模式：画竖线分隔主按钮区域与箭头区域
        if self.split {
            let arrow_w = self.height * 0.4;
            let sep_x = (self.x + self.width - arrow_w) as i32;
            let sep = Rectangle::new(sep_x, self.y as i32, 1, self.height as i32);
            let sep_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(sep, sep_attr)));
        }

        // 文本颜色：禁用 → 灰字；正常 → 主题按钮文字色
        let text_color = if self.is_disabled {
            Color::rgb(120, 120, 130)
        } else {
            theme.button_text_color
        };

        // 绘制图标（左侧）
        let mut text_x = self.x + 10.0;
        if let Some(ref icon_str) = self.icon {
            let icon_shape = Text::new(text_x as i32, (self.y + (self.height - font_size) / 2.0) as i32, icon_str.clone())
                .with_font(Font::new(theme.font_family.clone(), font_size));
            let icon_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(icon_shape, icon_attr)));
            text_x += font_size + 4.0;
        }

        // 绘制标签文本
        if !self.label.is_empty() {
            let label_shape = Text::new(text_x as i32, (self.y + (self.height - font_size) / 2.0) as i32, self.label.clone())
                .with_font(Font::new(theme.font_family.clone(), font_size));
            let label_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(label_shape, label_attr)));
        }

        // 绘制右侧箭头 ▼
        let arrow_color = if self.is_disabled {
            Color::rgb(120, 120, 130)
        } else {
            theme.select_arrow_color
        };
        let arrow_x = if self.split {
            // 分割模式：箭头在右侧区域居中
            let arrow_w = self.height * 0.4;
            self.x + self.width - arrow_w + (arrow_w - 10.0) / 2.0
        } else {
            self.x + self.width - 22.0
        };
        let arrow_y = self.y + (self.height - 10.0) / 2.0;
        let arrow_shape = Text::new(arrow_x as i32, arrow_y as i32, Self::ARROW_CHAR.to_string())
            .with_font(Font::new(theme.font_family.clone(), 10.0));
        let arrow_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(arrow_color)));
        render.draw_shape(Shape::Text(ShapeAttr(arrow_shape, arrow_attr)));
    }
}

impl Clickable for Dropdown {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        // 控件级禁用：不展开、不响应
        if self.is_disabled {
            return false;
        }

        let in_trigger = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;

        if in_trigger {
            // 分割按钮模式：点击主按钮区域派发 @click（不展开菜单），点击箭头区域展开菜单
            if self.split {
                let (main_x, main_y, main_w, main_h) = self.split_main_rect();
                let in_main = mx >= main_x && mx <= main_x + main_w
                    && my >= main_y && my <= main_y + main_h;
                if in_main {
                    // 主按钮区域：不展开菜单，返回 false 让事件冒泡派发 @click
                    self.is_pressed = true;
                    return false;
                }
                // 箭头区域：展开/收起菜单
                self.toggle();
                self.is_pressed = true;
                return true;
            }

            // 普通模式：点击触发器切换展开
            self.toggle();
            self.is_pressed = true;
            return true;
        }

        // 点击面板区域：命中菜单项
        if self.is_expanded {
            let (px, py, pw, _ph) = self.panel_hit_rect();
            if mx >= px && mx <= px + pw && my >= py && my <= py + _ph {
                // 计算命中的菜单项索引（相对内容坐标系：面板顶部 + 内边距 − 滚动偏移）
                let rel_y = my - py - Self::PANEL_PAD_Y + self.panel_scroll_value();
                let mut top = 0.0f32;
                for (_i, item) in self.items.iter().enumerate() {
                    let h = if item.separator { Self::SEP_H } else { Self::ITEM_H };
                    if rel_y >= top && rel_y < top + h {
                        // 禁用项 / 分割线：不派发
                        if item.separator || !item.enabled {
                            return true;
                        }
                        let cmd = item.command.clone().unwrap_or_else(|| item.label.clone());
                        self.pending_command = Some(cmd);
                        if self.hide_on_click {
                            self.hide();
                        }
                        return true;
                    }
                    top += h;
                }
            }
        }

        // 点击外部：收起面板
        if self.is_expanded {
            self.hide();
        }

        false
    }

    fn handle_mouse_release(&mut self) {
        self.is_pressed = false;
    }

    fn is_pressed(&self) -> bool {
        self.is_pressed
    }
}

/// widget_trait 侧的 Clickable 实现（on_click / set_click_callback）
impl crate::component::widget::widget_trait::Clickable for Dropdown {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Hoverable for Dropdown {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        // 控件级禁用：不高亮
        if self.is_disabled {
            self.is_hovered = false;
            self.hover_debounce_start = None;
            self.hover_pending_action = None;
            return;
        }

        let in_trigger = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;

        let in_panel = if self.is_expanded {
            let (px, py, pw, ph) = self.panel_hit_rect();
            mx >= px && mx <= px + pw && my >= py && my <= py + ph
        } else {
            false
        };

        self.is_hovered = in_trigger || in_panel;

        // hover 触发模式：鼠标进入触发器区域 150ms 后展开，离开触发器且离开面板 150ms 后收起
        if self.trigger() == DropdownTrigger::Hover {
            self.update_hover_debounce(in_trigger, in_panel);
        } else {
            // click 模式：清空防抖态
            self.hover_debounce_start = None;
            self.hover_pending_action = None;
        }

        // 更新面板内 hover 索引（共享给 Overlay render_fn）
        if self.is_expanded && in_panel {
            let (_px, py, _pw, _ph) = self.panel_hit_rect();
            // 与点击命中同口径：换算回内容坐标系（含滚动偏移）
            let rel_y = my - py - Self::PANEL_PAD_Y + self.panel_scroll_value();
            let mut top = 0.0f32;
            let mut found = -1i32;
            for (i, item) in self.items.iter().enumerate() {
                let h = if item.separator { Self::SEP_H } else { Self::ITEM_H };
                if rel_y >= top && rel_y < top + h {
                    if item.enabled && !item.separator {
                        found = i as i32;
                    }
                    break;
                }
                top += h;
            }
            self.hovered_index_shared.store(found, Ordering::Relaxed);
        } else if !in_panel {
            self.hovered_index_shared.store(-1, Ordering::Relaxed);
        }
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

/// hover 防抖常量：150ms（与 ContextMenu 子面板展开防抖同参数）
const HOVER_DEBOUNCE_MS: u128 = 150;

impl Dropdown {
    /// hover 触发模式的防抖逻辑：
    /// - 鼠标进入触发器且未展开 → 启动展开防抖，150ms 后展开
    /// - 鼠标离开触发器且离开面板且已展开 → 启动收起防抖，150ms 后收起
    /// - 防抖期间鼠标返回触发器/面板 → 取消收起防抖
    fn update_hover_debounce(&mut self, in_trigger: bool, in_panel: bool) {
        let now = Instant::now();

        if in_trigger && !self.is_expanded {
            // 鼠标在触发器上且未展开：需要展开
            match self.hover_pending_action {
                Some(true) => {
                    // 已有展开防抖，检查是否到期
                    if let Some(start) = self.hover_debounce_start {
                        if now.duration_since(start).as_millis() >= HOVER_DEBOUNCE_MS {
                            self.show();
                            self.hover_debounce_start = None;
                            self.hover_pending_action = None;
                        }
                    }
                }
                _ => {
                    // 新进入触发器：启动展开防抖
                    self.hover_debounce_start = Some(now);
                    self.hover_pending_action = Some(true);
                }
            }
        } else if !in_trigger && !in_panel && self.is_expanded {
            // 鼠标离开触发器且离开面板且已展开：需要收起
            match self.hover_pending_action {
                Some(false) => {
                    // 已有收起防抖，检查是否到期
                    if let Some(start) = self.hover_debounce_start {
                        if now.duration_since(start).as_millis() >= HOVER_DEBOUNCE_MS {
                            self.hide();
                            self.hover_debounce_start = None;
                            self.hover_pending_action = None;
                        }
                    }
                }
                _ => {
                    // 新离开：启动收起防抖
                    self.hover_debounce_start = Some(now);
                    self.hover_pending_action = Some(false);
                }
            }
        } else if (in_trigger || in_panel) && self.is_expanded {
            // 鼠标返回触发器或面板内：取消收起防抖
            if self.hover_pending_action == Some(false) {
                self.hover_debounce_start = None;
                self.hover_pending_action = None;
            }
        } else if !in_trigger && !self.is_expanded {
            // 鼠标不在触发器上且未展开：取消展开防抖
            if self.hover_pending_action == Some(true) {
                self.hover_debounce_start = None;
                self.hover_pending_action = None;
            }
        }
    }
}

impl Widget for Dropdown {
    fn render(&self, render: &mut dyn Render) {
        if self.show_trigger {
            self.render_trigger(render);
        }
        // 面板渲染由 Overlay 层负责；隐藏触发器不影响面板与命令事件。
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

    /// Dropdown 是可交互组件：需要被 ScrollView 等容器命中并转发鼠标事件
    fn is_interactive(&self) -> bool {
        true
    }

    // ===== 浮层宿主统一钩子 =====
    //
    // 展开态（is_expanded + 面板滚动）是纯运行期态；回注**不走 show()/hide()**——那两条
    // 会登记 `pending_visible_change`，重建回注不该向业务派发幽灵 `@visible-change`。

    fn overlay_host_state(&self) -> Option<crate::component::widget::widget_trait::OverlayHostState> {
        Some(crate::component::widget::widget_trait::OverlayHostState {
            kind: "Dropdown",
            is_visible: self.is_expanded,
            // 坐标只供重建诊断日志阅读；本件是布局驱动宿主，不回注它们。
            x: self.x,
            y: self.y,
            dragged: false,
        })
    }

    fn apply_overlay_host_state(&mut self, state: &crate::component::widget::widget_trait::OverlayHostState) {
        // 只回注展开态，**不回注 x/y**（与 `select.rs` 同款教训）：回注时机排在 layout 与
        // `{{}}` 绑定重放之后，写回旧坐标会让整树重建后位置永久冻结；面板锚点由紧随
        // 其后的 `show_host_create_overlay` 按当期 rect 现算。
        self.is_expanded = state.is_visible;
    }

    fn show_host_create_overlay(
        &mut self,
        id: u64,
        _win_w: f32,
        _win_h: f32,
    ) -> Option<crate::component::widget::widget_trait::OverlayEntry> {
        if !self.is_expanded {
            // 与 show() 同口径复位滚动，但不登记 pending_visible_change（回注非用户交互）
            self.panel_scroll = 0.0;
            self.panel_scroll_shared.store(0, Ordering::Relaxed);
            self.is_expanded = true;
        }
        Some(self.create_overlay_entry(id))
    }

    fn hide_host(&mut self) -> bool {
        self.is_expanded = false;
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // BindableWidget 派生宏自动生成的 set_bound_attr 处理绑定字段
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

// ===== 测试 =====

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropdown_new_defaults() {
        let d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.trigger_mode, "click");
        assert_eq!(d.placement, "bottom");
        assert!(d.hide_on_click);
        assert!(!d.split);
        assert!(!d.is_disabled);
        assert_eq!(d.size, "default");
        assert!(d.items.is_empty());
        assert!(!d.is_expanded);
    }

    #[test]
    fn dropdown_trigger_enum_parsing() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.trigger(), DropdownTrigger::Click);

        d.trigger_mode = "hover".to_string();
        assert_eq!(d.trigger(), DropdownTrigger::Hover);

        d.trigger_mode = "HOVER".to_string();
        assert_eq!(d.trigger(), DropdownTrigger::Hover);
    }

    #[test]
    fn dropdown_placement_enum_parsing() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.placement_enum(), DropdownPlacement::Bottom);

        d.placement = "top-start".to_string();
        assert_eq!(d.placement_enum(), DropdownPlacement::TopStart);

        d.placement = "bottom_end".to_string();
        assert_eq!(d.placement_enum(), DropdownPlacement::BottomEnd);
    }

    #[test]
    fn dropdown_size_enum_parsing() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.size_enum(), DropdownSize::Default);

        d.size = "large".to_string();
        assert_eq!(d.size_enum(), DropdownSize::Large);
        assert_eq!(d.size_enum().height(), 40.0);

        d.size = "small".to_string();
        assert_eq!(d.size_enum(), DropdownSize::Small);
        assert_eq!(d.size_enum().height(), 24.0);
    }

    #[test]
    fn dropdown_add_and_set_items() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item 1"));
        d.add_item(ContextMenuItem::leaf("Item 2"));
        d.add_separator();
        assert_eq!(d.item_count(), 3);

        d.set_items(vec![ContextMenuItem::leaf("Only")]);
        assert_eq!(d.item_count(), 1);
    }

    #[test]
    fn dropdown_show_hide_toggle() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));

        assert!(!d.is_expanded());
        d.show();
        assert!(d.is_expanded());
        assert_eq!(d.take_pending_visible_change(), Some(true));

        d.hide();
        assert!(!d.is_expanded());
        assert_eq!(d.take_pending_visible_change(), Some(false));

        d.toggle();
        assert!(d.is_expanded());
        d.toggle();
        assert!(!d.is_expanded());
    }

    #[test]
    fn dropdown_disabled_cannot_show() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));
        d.is_disabled = true;
        d.show();
        assert!(!d.is_expanded());
    }

    #[test]
    fn dropdown_empty_items_cannot_show() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.show();
        assert!(!d.is_expanded());
    }

    /// 缺陷 B 护栏：Dropdown 与 Select 同为布局驱动宿主，整树重建的回注只拾回展开态，
    /// 不得把上一帧快照的旧坐标盖回去（那会让位置永久冻结、缩窗后掉出窗外）。
    #[test]
    fn dropdown_reinjection_keeps_layout_position() {
        use crate::component::widget::widget_trait::{RuntimeState, Widget};

        let mut old = Dropdown::new(3072.0, 900.0, 160.0, 32.0);
        old.add_item(ContextMenuItem::leaf("Item"));
        old.is_expanded = true;
        let snap: RuntimeState = old
            .runtime_state_snapshot(&[])
            .expect("Dropdown 作为浮层宿主必须认领运行期态");

        // 新实例 = 缩窗后按当期布局重新定位的实例
        let mut fresh = Dropdown::new(2650.0, 900.0, 160.0, 32.0);
        fresh.add_item(ContextMenuItem::leaf("Item"));
        fresh.restore_runtime_state(snap);
        assert!(fresh.is_expanded, "回注后必须保持展开");
        assert_eq!(
            (fresh.x, fresh.y),
            (2650.0, 900.0),
            "位置必须沿用当期布局算出的新坐标，不被旧快照冻结"
        );
    }

    #[test]
    fn dropdown_click_trigger_toggles_expanded() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));

        // 点击触发器区域
        assert!(d.handle_mouse_click(50.0, 16.0));
        assert!(d.is_expanded());

        // 再次点击触发器区域
        assert!(d.handle_mouse_click(50.0, 16.0));
        assert!(!d.is_expanded());
    }

    #[test]
    fn dropdown_click_disabled_returns_false() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));
        d.is_disabled = true;

        assert!(!d.handle_mouse_click(50.0, 16.0));
        assert!(!d.is_expanded());
    }

    #[test]
    fn dropdown_split_mode_main_click_does_not_expand() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));
        d.split = true;

        // 点击主按钮区域（左侧）
        let result = d.handle_mouse_click(30.0, 16.0);
        assert!(!result); // 返回 false 让事件冒泡派发 @click
        assert!(!d.is_expanded()); // 不展开
    }

    #[test]
    fn dropdown_split_mode_arrow_click_expands() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));
        d.split = true;

        // 点击箭头区域（右侧）
        let result = d.handle_mouse_click(90.0, 16.0);
        assert!(result);
        assert!(d.is_expanded());
    }

    /// 缺口 E 回归钉子：`split_main_hit` 必须与 `handle_mouse_click` 的主/箭头分支**同源**。
    ///
    /// 转发腿（注册表主表臂、ScrollView 内部件臂）都只看 `handle_mouse_click` 的返回值，
    /// 而主按钮区是刻意返回 `false` 的 ⇒ 靠这条判据补派 `@click`。两处口径一旦漂移，
    /// 症状就是「按钮点得亮（is_pressed）但 @click 静默不回调」。
    #[test]
    fn dropdown_split_main_hit_matches_click_branch() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));

        // 非 split：整条触发器都是「展开区」，一律不算主按钮命中
        assert!(!d.split_main_hit(10.0, 16.0));

        d.split = true;
        // 主区（宽 = 100 − 32×0.4 = 87.2）
        assert!(d.split_main_hit(10.0, 16.0));
        assert!(d.split_main_hit(86.0, 16.0));
        // 箭头区（右侧 12.8）
        assert!(!d.split_main_hit(90.0, 16.0));
        // 触发器外（下方 / 右侧）
        assert!(!d.split_main_hit(10.0, 40.0));
        assert!(!d.split_main_hit(140.0, 16.0));

        // 同源校验：主区这点上 handle_mouse_click 返回 false、不展开，判据须同步为 true
        assert!(!d.handle_mouse_click(86.0, 16.0));
        assert!(!d.is_expanded());
        assert!(d.split_main_hit(86.0, 16.0));
        // 反过来：箭头区这点上 handle_mouse_click 展开并返回 true，判据须为 false（不补派 @click）
        assert!(d.handle_mouse_click(90.0, 16.0));
        assert!(d.is_expanded());
        assert!(!d.split_main_hit(90.0, 16.0));

        // 禁用：不展开也不回调，两条路径一起收紧
        d.is_disabled = true;
        assert!(!d.split_main_hit(10.0, 16.0));
        assert!(!d.handle_mouse_click(10.0, 16.0));
    }

    #[test]
    fn dropdown_panel_geometry() {
        let mut d = Dropdown::new(10.0, 20.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("A"));
        d.add_item(ContextMenuItem::leaf("B"));
        d.add_item(ContextMenuItem::separator());
        d.add_item(ContextMenuItem::leaf("C"));

        // 面板高度 = 3 * ITEM_H + 1 * SEP_H + 2 * PANEL_PAD_Y
        let expected_h = 3.0 * 32.0 + 9.0 + 2.0 * 4.0;
        let (_, _, pw, ph) = d.panel_rect();
        assert_eq!(pw, 100.0);
        assert!((ph - expected_h).abs() < 0.01);
    }

    #[test]
    fn dropdown_bindable_widget_set_bound_attr() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);

        assert!(d.set_bound_attr("trigger", "hover"));
        assert_eq!(d.trigger_mode, "hover");

        assert!(d.set_bound_attr("placement", "top-start"));
        assert_eq!(d.placement, "top-start");

        assert!(d.set_bound_attr("hide-on-click", "false"));
        assert!(!d.hide_on_click);

        assert!(d.set_bound_attr("split", "true"));
        assert!(d.split);

        assert!(d.set_bound_attr("disabled", "true"));
        assert!(d.is_disabled);

        assert!(d.set_bound_attr("size", "large"));
        assert_eq!(d.size, "large");

        assert!(d.set_bound_attr("label", "操作"));
        assert_eq!(d.label, "操作");

        assert!(d.show_trigger, "默认仍绘制触发器，保持既有组件行为");
        assert!(d.set_bound_attr("show-trigger", "false"));
        assert!(!d.show_trigger, "隐藏触发器只影响绘制，不改变菜单能力");
        d.is_disabled = false;
        d.add_item(ContextMenuItem::leaf("测试项"));
        d.show();
        assert!(d.is_expanded, "隐藏触发器后仍可展开菜单");
    }

    #[test]
    fn dropdown_is_interactive() {
        let d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert!(d.is_interactive());
    }

    #[test]
    fn dropdown_name_field() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.name, "");

        // 通过 set_bound_attr 设置 name（BindableWidget 派生宏自动生成）
        assert!(d.set_bound_attr("name", "my_dropdown"));
        assert_eq!(d.name, "my_dropdown");
    }

    // =====  余项（X1 贴屏 / X2 面板滚动）=====

    /// `n` 项菜单，使用独立 command 字段。
    fn dropdown_with_items(n: usize) -> Dropdown {
        let mut d = Dropdown::new(20.0, 40.0, 120.0, 32.0);
        d.set_items((0..n).map(|i| {
            let mut it = ContextMenuItem::leaf(&format!("item{}", i));
            it.command = Some(format!("cmd{}", i));
            it
        }).collect());
        d
    }

    /// 只记录「裁剪窗口 + 文本条数」的探针渲染器：钉住 Overlay 的绘制口径，不需要真像素。
    #[derive(Default)]
    struct DrawProbe {
        clips: Vec<(i32, i32, u32, u32)>,
        texts: usize,
        shapes: usize,
    }

    impl Render for DrawProbe {
        fn draw_shape(&mut self, shape: Shape) {
            self.shapes += 1;
            if let Shape::Text(_) = shape {
                self.texts += 1;
            }
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32) {
            self.clips.push((x, y, width, height));
        }
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool {
            false
        }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
    }

    ///  回归钉子：面板**绘制高必须等于命中矩形高**。
    ///
    /// 旧实现在 render_fn 里另按 `items` 全量算高（12 项 = 392px），命中侧用的却是 8 项钳制高
    /// （264px），第 9 项起「画得出来点不进去」；且没有任何滚动偏移参与绘制。
    #[test]
    fn dropdown_panel_draw_height_equals_hit_height() {
        let mut d = dropdown_with_items(12);
        d.viewport = (800.0, 600.0);
        d.show();
        let entry = d.create_overlay_entry(7);
        let (px, py, pw, ph) = d.panel_rect();

        let mut probe = DrawProbe::default();
        (entry.render_fn)(&mut probe);

        assert_eq!(probe.clips.len(), 1, "面板内容应恰好套一层裁剪窗口");
        let (cx, cy, cw, ch) = probe.clips[0];
        assert_eq!((cx, cy), (px as i32, py as i32), "裁剪窗口左上角即面板矩形");
        assert_eq!(cw as f32, pw);
        assert_eq!(ch as f32, ph, "绘制裁剪高 == 命中矩形高（绘制/命中同源）");
        assert_eq!(ph, d.panel_visible_height(), "面板高须是钳制后的可见高");
        // 可见 8 行 + 第 9 行露出的 4px 余量（与 Select 同口径的边界宽容，超出部分被裁剪窗口切掉）；
        // 关键是**不再按 12 行全量绘制**——旧实现在这里画 12 行、命中矩形只有 8 行。
        assert!(
            probe.texts <= Dropdown::MAX_DROPDOWN_ROWS + 1 && probe.texts < 12,
            "只该画可见窗口内的行，实得 {} 行",
            probe.texts
        );
        assert!(d.panel_needs_scroll(), "12 项内容超出 8 行 ⇒ 该可滚动");
    }

    /// 收起态快照（Overlay 条目尚未注销时）不得画任何东西。
    #[test]
    fn dropdown_collapsed_overlay_draws_nothing() {
        let d = dropdown_with_items(3);
        let entry = d.create_overlay_entry(7);
        let mut probe = DrawProbe::default();
        (entry.render_fn)(&mut probe);
        assert_eq!(probe.shapes, 0, "未展开的条目不该绘制任何图形");
    }

    /// 滚动后绘制与命中同步位移 —— 滚两行后首行指向第 3 项，滚到底后末行指向第 12 项。
    /// 旧实现里第 9–12 项无论怎么滚都点不进去。
    #[test]
    fn dropdown_scrolled_click_maps_to_visible_row() {
        let mut d = dropdown_with_items(12);
        d.viewport = (800.0, 600.0);
        d.show();
        let (px, py, _pw, ph) = d.panel_rect();

        // 未滚动：面板首行 = items[0]（hide_on_click 默认 true ⇒ 这次点击顺带收起）
        assert!(d.handle_mouse_click(px + 5.0, py + Dropdown::PANEL_PAD_Y + 1.0));
        assert_eq!(d.take_pending_command(), Some("cmd0".to_string()));
        assert!(!d.is_expanded);

        // 重新展开须回到顶部，再滚两行 ⇒ 面板首行该指向 items[2]
        d.show();
        assert_eq!(d.panel_scroll_value(), 0.0, "展开须回到顶部");
        assert!(d.scroll_panel_by(2.0 * Dropdown::ITEM_H));
        assert!(d.handle_mouse_click(px + 5.0, py + Dropdown::PANEL_PAD_Y + 1.0));
        assert_eq!(d.take_pending_command(), Some("cmd2".to_string()), "滚两行后首行 = 第 3 项");

        // 滚到底：钳制高内的末行该命中最后一项（旧实现里这一行根本不存在于命中矩形）
        d.show();
        assert!(d.scroll_panel_by(d.panel_scroll_max()));
        assert!(d.handle_mouse_click(px + 5.0, py + ph - Dropdown::PANEL_PAD_Y - 1.0));
        assert_eq!(d.take_pending_command(), Some("cmd11".to_string()), "滚到底后末行 = 第 12 项");
    }

    /// 视口注入后的贴屏行为（纵向翻转、纵向夹取、横向左右移），以及 `(0,0)` 退回一期几何。
    #[test]
    fn dropdown_panel_rect_adheres_to_viewport() {
        let mut d = dropdown_with_items(8);
        let ph = d.panel_visible_height();
        assert_eq!(ph, 8.0 * Dropdown::ITEM_H + 2.0 * Dropdown::PANEL_PAD_Y);
        d.y = 540.0;

        // 未注入视口 ⇒ 逐字退回一期行为（正下方，越界不管），既有单测与早期帧不受影响
        d.viewport = (0.0, 0.0);
        assert_eq!(d.panel_rect().1, 540.0 + 32.0 + 2.0);

        // 注入 800×600 ⇒ 下方放不下（574 + 264 > 600）⇒ 翻到触发器上方
        d.viewport = (800.0, 600.0);
        assert_eq!(d.panel_rect().1, 540.0 - ph - 2.0);

        // 上下都放不下（窗口只有 100 高）⇒ 夹进可视区（退化到边距值，绝不越界为负）
        d.viewport = (800.0, 100.0);
        let clamped_y = d.panel_rect().1;
        assert!((clamped_y - Dropdown::VIEWPORT_MARGIN).abs() < 0.01, "夹取后 y = {clamped_y}");

        // 横向：右缘越界 ⇒ 左移留边距；左缘越界 ⇒ 右移留边距
        d.viewport = (800.0, 600.0);
        d.x = 760.0;
        assert_eq!(d.panel_rect().0, 800.0 - 120.0 - Dropdown::VIEWPORT_MARGIN);
        d.x = -30.0;
        assert_eq!(d.panel_rect().0, Dropdown::VIEWPORT_MARGIN);
    }

    /// 滚动判据按**高度**而非项数（分割线只占 `SEP_H`），且越界偏移会被夹回并同步共享原子。
    #[test]
    fn dropdown_scroll_need_is_height_based() {
        let mut d = dropdown_with_items(8);
        assert!(!d.panel_needs_scroll(), "刚好 8 行不必滚动");
        assert_eq!(d.panel_scroll_max(), 0.0);
        assert!(!d.scroll_panel_by(30.0), "无可滚内容时不该位移");

        let mut d = dropdown_with_items(12);
        assert!(d.panel_needs_scroll());
        assert!(d.panel_scroll_max() > 0.0);
        // 运行期 `set_items` 缩小内容后旧偏移会越界 ⇒ 夹回上限并写回共享原子
        d.panel_scroll = 999.0;
        d.clamp_panel_scroll();
        assert_eq!(d.panel_scroll, d.panel_scroll_max());
        assert_eq!((d.panel_scroll * 100.0) as i32, d.panel_scroll_shared.load(Ordering::Relaxed));
    }

    /// `panel_hit_rect` 是内容坐标系（注册表/ScrollView 转发进来的鼠标 y 已加回 `scroll_offset`），
    /// `panel_rect` 是屏幕坐标系（Overlay 绘制）。顶层未滚动时两者相同。
    #[test]
    fn dropdown_hit_rect_offsets_by_scroll() {
        let mut d = dropdown_with_items(4);
        d.viewport = (800.0, 600.0);
        assert_eq!(d.panel_hit_rect(), d.panel_rect(), "scroll_offset=0 时两矩形逐字相同");
        d.scroll_offset = 60.0;
        let (px, py, pw, ph) = d.panel_rect();
        assert_eq!(d.panel_hit_rect(), (px, py + 60.0, pw, ph), "命中矩形须折算回内容坐标");
    }
}
