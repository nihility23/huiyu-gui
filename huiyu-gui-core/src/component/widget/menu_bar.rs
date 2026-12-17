use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::shape::ShapeAttr;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::{Clickable, OverlayEntry, Widget};

#[derive(Clone, PartialEq)]
pub enum MenuItemType {
    Normal,
    Checkbox,
    Radio,
    Separator,
}

#[derive(Clone)]
pub struct MenuItem {
    pub label: String,
    pub item_type: MenuItemType,
    pub enabled: bool,
    pub checked: bool,
    pub shortcut: Option<String>,
    pub submenu: Option<Vec<MenuItem>>,
    /// 子菜单项 @click 回调 handler 名（点击该子项时冒泡派发）
    pub click_handler: Option<String>,
}

impl MenuItem {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            item_type: MenuItemType::Normal,
            enabled: true,
            checked: false,
            shortcut: None,
            submenu: None,
            click_handler: None,
        }
    }

    pub fn with_shortcut(mut self, shortcut: &str) -> Self {
        self.shortcut = Some(shortcut.to_string());
        self
    }

    pub fn with_submenu(mut self, submenu: Vec<MenuItem>) -> Self {
        self.submenu = Some(submenu);
        self
    }

    pub fn with_click_handler(mut self, handler: &str) -> Self {
        self.click_handler = Some(handler.to_string());
        self
    }

    pub fn set_checkbox(mut self) -> Self {
        self.item_type = MenuItemType::Checkbox;
        self
    }

    pub fn set_radio(mut self) -> Self {
        self.item_type = MenuItemType::Radio;
        self
    }

    pub fn set_separator() -> Self {
        Self {
            label: "".to_string(),
            item_type: MenuItemType::Separator,
            enabled: true,
            checked: false,
            shortcut: None,
            submenu: None,
            click_handler: None,
        }
    }

    /// 链式设置可用状态（`false` 置灰、不可点击派发）。
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// MenuBar 点击处理结果（供 registry / ScrollView 决定 Overlay 注册/注销与事件派发）
///
/// 坐标语义：`mx/my` 为内容空间坐标（与组件 x/y 同坐标系）；Overlay 命中路径传入屏幕坐标，
/// 调用方需先加回 scroll_offset（与 DatePicker 一致）。
pub enum MenuBarClickAction {
    /// 未命中组件，无需处理
    Ignored,
    /// 展开/切换到某个顶级菜单：需注册（重注册）下拉 Overlay
    Expand(OverlayEntry),
    /// 收起下拉：需注销 Overlay；Some(handler) 表示选中了带 @click 的子项
    Collapse(Option<String>),
}

/// MenuBar 悬停处理结果（供 registry / ScrollView 决定下拉浮层的注册/注销，仿 MenuBarClickAction）。
///
/// 与点击不同，悬停不产生选中回调，仅在“展开/切换”与“离开收起”时告知浮层变更。
pub enum MenuBarHoverAction {
    /// 无需变更 Overlay（仅高亮/子项悬停变化）
    None,
    /// 需注册/重注册下拉 Overlay（滑过某个带子菜单的顶级菜单，展开或切换）
    Register(OverlayEntry),
    /// 需注销下拉 Overlay（指针离开菜单栏与下拉面板，收起）
    Unregister,
}

/// 菜单栏结构体
/// 顶部菜单栏组件，包含多个下拉菜单，支持展开/收起和交互操作。
/// 下拉面板以 Overlay 浮层渲染（悬浮于兄弟组件之上，避免被覆盖）。
pub struct MenuBar {
    /// DSL 中的字符串标识（`id: xxx`），供 WidgetFactory::with_menu_bar_by_id 命令式定位，
    /// 以便在 on_create / 回调中动态编辑菜单与子菜单（增删顶级菜单、改写其 submenu）。
    pub id: String,
    /// 菜单栏的x坐标位置
    pub x: f32,
    /// 菜单栏的y坐标位置
    pub y: f32,
    /// 菜单栏的宽度
    pub width: f32,
    /// 菜单栏的高度
    pub height: f32,
    /// 包含的顶级菜单项列表
    menus: Vec<MenuItem>,
    /// 当前打开的菜单索引（可选）
    open_menu_index: Option<usize>,
    /// 当前悬停的菜单索引（可选）
    hovered_menu_index: Option<usize>,
    /// 当前展开是否由「鼠标滑过」触发（而非点击）。
    /// 滑过已展开后用户紧跟着点击同一菜单时，这一下是「确认展开」，不能当成「再点收起」，
    /// 否则「移到文件→点击」会变成只高亮、面板瞬间消失（缺陷 BUG-003）。
    opened_by_hover: bool,
    /// 当前悬停的子菜单项索引 (menu_index, item_index)
    hovered_item_index: Option<(usize, usize)>,
    /// 菜单栏是否获得焦点
    pub is_focused: bool,
    /// 所在 ScrollView 的滚动偏移（由 ScrollView 在点击/移动时写入）。Overlay 以屏幕坐标
    /// 渲染/命中，下拉面板 y 需减去该偏移；顶层 MenuBar 该值为 0。
    pub scroll_offset: f32,
    /// 与 overlay render_fn 共享的下拉项悬停索引（-1 表示无），面板重绘不依赖重注册
    hovered_item_shared: Arc<AtomicI32>,
    /// 当前在下拉面板内展开级联子面板的一级项索引（嵌套 Menu 分支项；None 表示无）
    open_sub_index: Option<usize>,
    /// 与 overlay render_fn 共享的级联二级面板悬停索引（-1 表示无）
    sub_hover_shared: Arc<AtomicI32>,
    /// 浅色主题开关（用于融入白色头部等浅底场景）；默认 false 保持原有深灰配色
    pub light: bool,
    /// 顶级菜单文字字号（DSL `font-size` 可调，默认 14）
    pub font_size: f32,
    /// 顶级菜单项左右内边距之和（DSL `item-padding` 可调，默认 20；值越大项间距越宽松）
    pub item_padding: f32,
}

/// 下拉面板宽度
const SUBMENU_W: f32 = 150.0;
/// 下拉项高度
const SUBMENU_ITEM_H: f32 = 25.0;

/// MenuBar 调色板：菜单栏底色/悬停底/文字，下拉面板底色/边框/项悬停底/项文字/禁用文字/分隔线/快捷键文字
struct MenuPalette {
    bar_bg: Color,
    bar_hover_bg: Color,
    bar_text: Color,
    bottom_line: Color,
    panel_bg: Color,
    panel_border: Color,
    item_hover_bg: Color,
    item_text: Color,
    item_disabled_text: Color,
    separator: Color,
    shortcut_text: Color,
}

/// 深色主题调色板（历史默认，menu_toolbar_api 等既有场景沿用）
fn dark_palette() -> MenuPalette {
    MenuPalette {
        bar_bg: Color::rgb(45, 45, 50),
        bar_hover_bg: Color::rgb(70, 70, 80),
        bar_text: Color::rgb(220, 220, 220),
        bottom_line: Color::rgb(80, 80, 90),
        panel_bg: Color::rgb(50, 50, 55),
        panel_border: Color::rgb(80, 80, 90),
        item_hover_bg: Color::rgb(70, 70, 80),
        item_text: Color::rgb(220, 220, 220),
        item_disabled_text: Color::rgb(120, 120, 130),
        separator: Color::rgb(80, 80, 90),
        shortcut_text: Color::rgb(150, 150, 150),
    }
}

/// 浅色主题调色板（融入白色头部，菜单文本深色、面板白底浅边）
fn light_palette() -> MenuPalette {
    MenuPalette {
        bar_bg: Color::rgb(255, 255, 255),
        bar_hover_bg: Color::rgb(236, 245, 255),
        bar_text: Color::rgb(48, 49, 51),
        bottom_line: Color::rgb(255, 255, 255),
        panel_bg: Color::rgb(255, 255, 255),
        panel_border: Color::rgb(220, 223, 230),
        item_hover_bg: Color::rgb(245, 247, 250),
        item_text: Color::rgb(48, 49, 51),
        item_disabled_text: Color::rgb(192, 196, 199),
        separator: Color::rgb(220, 223, 230),
        shortcut_text: Color::rgb(144, 147, 153),
    }
}

impl MenuBar {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        Self {
            id: String::new(),
            x, y,
            width,
            height: 30.0,
            menus: Vec::new(),
            open_menu_index: None,
            hovered_menu_index: None,
            opened_by_hover: false,
            hovered_item_index: None,
            is_focused: false,
            scroll_offset: 0.0,
            hovered_item_shared: Arc::new(AtomicI32::new(-1)),
            open_sub_index: None,
            sub_hover_shared: Arc::new(AtomicI32::new(-1)),
            light: false,
            font_size: 14.0,
            item_padding: 20.0,
        }
    }

    pub fn add_menu(&mut self, menu: MenuItem) {
        self.menus.push(menu);
    }

    /// 整体替换顶级菜单列表（供命令式动态重建菜单结构）。
    pub fn set_menus(&mut self, menus: Vec<MenuItem>) {
        self.menus = menus;
    }

    /// 清空所有顶级菜单。
    pub fn clear_menus(&mut self) {
        self.menus.clear();
        self.close_menu();
    }

    /// 可变借用顶级菜单列表，供外部就地增删改（含改写各项的 submenu）。
    pub fn menus_mut(&mut self) -> &mut Vec<MenuItem> {
        &mut self.menus
    }

    pub fn open_menu_at_index(&mut self, index: usize) {
        self.open_menu_index = Some(index);
        self.opened_by_hover = false;
        self.open_sub_index = None;
        self.sub_hover_shared.store(-1, Ordering::Relaxed);
    }

    /// 悬停展开专用入口：与点击展开同源，但标记来源为 hover，
    /// 供紧随其后的同项点击判定为「确认展开」而非「再次点击收起」（BUG-003）。
    fn open_menu_by_hover(&mut self, index: usize) {
        self.open_menu_at_index(index);
        self.opened_by_hover = true;
    }

    pub fn close_menu(&mut self) {
        self.open_menu_index = None;
        self.opened_by_hover = false;
        self.open_sub_index = None;
        self.hovered_item_index = None;
        self.hovered_item_shared.store(-1, Ordering::Relaxed);
        self.sub_hover_shared.store(-1, Ordering::Relaxed);
    }

    /// 当前是否展开着某个顶级菜单的下拉面板（供 registry 判定点击外部时收起）
    pub fn is_open(&self) -> bool {
        self.open_menu_index.is_some()
    }

    /// 顶级菜单宽度：按字体实际宽度估算（CJK 按 1.0×字号、拉丁按 0.6×字号）+ 左右内边距 item_padding。
    fn menu_width(&self, label: &str) -> f32 {
        let chars = label.chars().count() as f32;
        let cjk = label.chars().filter(|c| *c as u32 > 0x2e80).count() as f32;
        let text_w = (chars - cjk) * self.font_size * 0.6 + cjk * self.font_size;
        text_w + self.item_padding
    }

    /// 第 index 个顶级菜单的起始 x（内容/屏幕横坐标一致，仅纵向受滚动影响）
    fn menu_start_x(&self, index: usize) -> f32 {
        (0..index).map(|i| self.menu_width(&self.menus[i].label)).sum::<f32>() + self.x
    }

    /// 展开中且带子项的下拉面板矩形（内容坐标）。无展开子菜单返回 None。
    fn submenu_content_rect(&self) -> Option<(f32, f32, f32, f32)> {
        let mi = self.open_menu_index?;
        let items = self.menus.get(mi)?.submenu.as_ref()?;
        if items.is_empty() {
            return None;
        }
        Some((
            self.menu_start_x(mi),
            self.y + self.height,
            Self::panel_width(items),
            items.len() as f32 * SUBMENU_ITEM_H,
        ))
    }

    /// 估算下拉面板宽度：按各项文本（CJK 1.0×字号、拉丁 0.6×字号）+ 快捷键 +
    /// 勾选/箭头预留计算，下限 SUBMENU_W(150)、上限 340。
    fn panel_width(items: &[MenuItem]) -> f32 {
        let est = |s: &str| -> f32 {
            let chars = s.chars().count() as f32;
            let cjk = s.chars().filter(|c| *c as u32 > 0x2e80).count() as f32;
            (chars - cjk) * 14.0 * 0.6 + cjk * 14.0
        };
        let mut w = SUBMENU_W;
        for it in items {
            if it.item_type == MenuItemType::Separator {
                continue;
            }
            let mut need = est(&it.label) + est(it.shortcut.as_deref().unwrap_or("")) + 26.0;
            if it.checked {
                need += 16.0;
            }
            if it.submenu.as_ref().map_or(false, |s| !s.is_empty()) {
                need += 16.0;
            }
            w = w.max(need);
        }
        w.min(340.0)
    }

    /// 级联二级面板矩形（内容坐标）：紧贴一级面板右侧、顶端对齐展开项。无级联展开返回 None。
    fn sub_panel_rect(&self) -> Option<(f32, f32, f32, f32)> {
        let (px, py, pw, _ph) = self.submenu_content_rect()?;
        let si = self.open_sub_index?;
        let mi = self.open_menu_index?;
        let subs = self.menus.get(mi)?.submenu.as_ref()?.get(si)?.submenu.as_ref()?;
        if subs.is_empty() {
            return None;
        }
        Some((
            px + pw,
            py + si as f32 * SUBMENU_ITEM_H,
            Self::panel_width(subs),
            subs.len() as f32 * SUBMENU_ITEM_H,
        ))
    }

    /// 命中顶级菜单索引（内容坐标）
    fn hit_top_menu(&self, mx: f32, my: f32) -> Option<usize> {
        if my < self.y || my > self.y + self.height {
            return None;
        }
        let mut x_offset = self.x;
        for (i, m) in self.menus.iter().enumerate() {
            let w = self.menu_width(&m.label);
            if mx >= x_offset && mx <= x_offset + w {
                return Some(i);
            }
            x_offset += w;
        }
        None
    }

    /// 处理点击，返回 Overlay 注册/注销动作与被选中子项的 @click handler。
    pub fn handle_click(&mut self, mx: f32, my: f32, source_id: u64) -> MenuBarClickAction {
        // 1. 顶级菜单栏区域点击
        if let Some(i) = self.hit_top_menu(mx, my) {
            if self.open_menu_index == Some(i) {
                // 滑过展开后紧跟着的这一下点击是「确认展开」，不是「再次点击收起」。
                // 确认后清标记：此后再点同一项才按切换语义收起（BUG-003）。
                if self.opened_by_hover {
                    self.opened_by_hover = false;
                    self.hovered_item_index = None;
                    self.hovered_item_shared.store(-1, Ordering::Relaxed);
                    return MenuBarClickAction::Expand(self.create_overlay_entry(source_id));
                }
                // 点击展开的菜单，再次点击同一菜单 → 收起
                self.close_menu();
                return MenuBarClickAction::Collapse(None);
            }
            self.open_menu_at_index(i);
            self.hovered_item_index = None;
            self.hovered_item_shared.store(-1, Ordering::Relaxed);
            return MenuBarClickAction::Expand(self.create_overlay_entry(source_id));
        }

        // 2. 级联二级面板命中（先判：其紧贴一级面板右侧，两者不重叠）
        if let Some((sx, sy, sw, sh)) = self.sub_panel_rect() {
            if mx >= sx && mx <= sx + sw && my >= sy && my <= sy + sh {
                let si = self.open_sub_index.unwrap();
                let mi = self.open_menu_index.unwrap();
                let subs = self.menus[mi].submenu.as_ref()
                    .and_then(|s| s.get(si))
                    .and_then(|it| it.submenu.clone())
                    .unwrap_or_default();
                let idx = ((my - sy) / SUBMENU_ITEM_H) as usize;
                if idx < subs.len() {
                    let item = &subs[idx];
                    if item.item_type == MenuItemType::Separator || !item.enabled {
                        return MenuBarClickAction::Expand(self.create_overlay_entry(source_id));
                    }
                    let handler = item.click_handler.clone();
                    self.close_menu();
                    return MenuBarClickAction::Collapse(handler);
                }
                return MenuBarClickAction::Expand(self.create_overlay_entry(source_id));
            }
        }

        // 3. 一级下拉面板展开时，判断是否点击面板内
        if let Some((px, py, pw, ph)) = self.submenu_content_rect() {
            if mx >= px && mx <= px + pw && my >= py && my <= py + ph {
                let mi = self.open_menu_index.unwrap();
                let idx = ((my - py) / SUBMENU_ITEM_H) as usize;
                let items = self.menus[mi].submenu.clone().unwrap_or_default();
                if idx < items.len() {
                    let item = &items[idx];
                    // 分支项（含子面板）：保持展开，重注册刷新悬停与级联状态
                    if item.submenu.as_ref().map_or(false, |s| !s.is_empty()) {
                        self.open_sub_index = Some(idx);
                        self.sub_hover_shared.store(-1, Ordering::Relaxed);
                        return MenuBarClickAction::Expand(self.create_overlay_entry(source_id));
                    }
                    if item.item_type == MenuItemType::Separator || !item.enabled {
                        // 分隔符/禁用项：不关闭，保持展开（重注册以刷新悬停）
                        return MenuBarClickAction::Expand(self.create_overlay_entry(source_id));
                    }
                    let handler = item.click_handler.clone();
                    self.close_menu();
                    return MenuBarClickAction::Collapse(handler);
                }
                return MenuBarClickAction::Expand(self.create_overlay_entry(source_id));
            }
            // 点击在面板外（且非顶级菜单）→ 收起
            self.close_menu();
            return MenuBarClickAction::Collapse(None);
        }

        // 4. 未展开任何下拉且未命中菜单
        MenuBarClickAction::Ignored
    }

    /// 处理鼠标移动（`mx/my` 为屏幕坐标），实现“滑过即展开、离开即收起”：
    /// - 滑过某个带子菜单的顶级菜单 → 展开/切换到该项（`Register`）；
    /// - 滑到下拉面板内 → 保持展开并更新子项悬停；
    /// - 指针离开菜单栏与面板 → 收起（`Unregister`）。
    /// 返回 (菜单栏变化, 面板变化, Overlay 动作)。
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32, source_id: u64) -> (bool, bool, MenuBarHoverAction) {
        let screen_y = self.y - self.scroll_offset;
        let mut base_changed = false;
        let mut panel_changed = false;

        // 命中的顶级菜单列（鼠标在菜单栏屏幕矩形内）
        let mut over_top: Option<usize> = None;
        if my >= screen_y && my <= screen_y + self.height {
            let mut x_offset = self.x;
            for (i, m) in self.menus.iter().enumerate() {
                let w = self.menu_width(&m.label);
                if mx >= x_offset && mx <= x_offset + w {
                    over_top = Some(i);
                    break;
                }
                x_offset += w;
            }
        }

        // 是否落在当前展开面板（屏幕矩形）内
        let over_panel = self.submenu_content_rect().map_or(false, |(px, py, pw, ph)| {
            let sy = py - self.scroll_offset;
            mx >= px && mx <= px + pw && my >= sy && my <= sy + ph
        });
        // 是否落在级联二级面板（屏幕矩形）内
        let over_sub = self.sub_panel_rect().map_or(false, |(sx, sy, sw, sh)| {
            let sy = sy - self.scroll_offset;
            mx >= sx && mx <= sx + sw && my >= sy && my <= sy + sh
        });

        // 顶级菜单悬停高亮：命中列优先；否则在面板内时保持展开项高亮；均不满足则清除
        let hover_index = over_top.or(if self.is_open() && (over_panel || over_sub) { self.open_menu_index } else { None });
        if hover_index != self.hovered_menu_index {
            self.hovered_menu_index = hover_index;
            base_changed = true;
        }

        // 展开状态与 Overlay 动作
        let mut action = MenuBarHoverAction::None;
        if let Some(i) = over_top {
            // 滑过顶级菜单：有子菜单则展开/切换；无子菜单则收起当前展开
            let has_submenu = self
                .menus
                .get(i)
                .and_then(|m| m.submenu.as_ref())
                .map_or(false, |s| !s.is_empty());
            if has_submenu {
                if self.open_menu_index != Some(i) {
                    self.open_menu_by_hover(i);
                    self.hovered_item_index = None;
                    self.hovered_item_shared.store(-1, Ordering::Relaxed);
                    base_changed = true;
                    action = MenuBarHoverAction::Register(self.create_overlay_entry(source_id));
                }
            } else if self.is_open() {
                self.close_menu();
                base_changed = true;
                action = MenuBarHoverAction::Unregister;
            }
        } else if over_panel {
            // 下拉面板项悬停（基于面板屏幕矩形）
            if let Some((px, py, pw, ph)) = self.submenu_content_rect() {
                let sy = py - self.scroll_offset;
                let old = self.hovered_item_index;
                let mut nh: Option<(usize, usize)> = None;
                if mx >= px && mx <= px + pw && my >= sy && my <= sy + ph {
                    let idx = ((my - sy) / SUBMENU_ITEM_H) as usize;
                    if idx < self.menus[self.open_menu_index.unwrap()].submenu.as_ref().map(|s| s.len()).unwrap_or(0) {
                        nh = Some((self.open_menu_index.unwrap(), idx));
                    }
                }
                if nh != old {
                    self.hovered_item_index = nh;
                    self.hovered_item_shared.store(nh.map(|(_, i)| i as i32).unwrap_or(-1), Ordering::Relaxed);
                    panel_changed = true;
                }
                // 悬停分支项 → 级联展开/切换；悬停普通项 → 收起级联。
                // 展开状态变化会改变 Overlay bounds（二级面板并入），需重注册。
                let mi = self.open_menu_index.unwrap();
                let new_sub = nh.and_then(|(_, idx)| {
                    self.menus.get(mi)
                        .and_then(|m| m.submenu.as_ref())
                        .and_then(|s| s.get(idx))
                        .and_then(|it| it.submenu.as_ref())
                        .filter(|ss| !ss.is_empty())
                        .map(|_| idx)
                });
                if new_sub != self.open_sub_index {
                    self.open_sub_index = new_sub;
                    self.sub_hover_shared.store(-1, Ordering::Relaxed);
                    panel_changed = true;
                    action = MenuBarHoverAction::Register(self.create_overlay_entry(source_id));
                }
            }
        } else if over_sub {
            // 悬停级联二级面板：保持两级展开，仅更新二级高亮
            if let Some((sx, sy, sw, sh)) = self.sub_panel_rect() {
                let sy = sy - self.scroll_offset;
                let old = self.sub_hover_shared.load(Ordering::Relaxed);
                let mut nh = -1i32;
                if mx >= sx && mx <= sx + sw && my >= sy && my <= sy + sh {
                    let idx = ((my - sy) / SUBMENU_ITEM_H) as usize;
                    let mi = self.open_menu_index.unwrap();
                    let si = self.open_sub_index.unwrap();
                    let len = self.menus.get(mi)
                        .and_then(|m| m.submenu.as_ref())
                        .and_then(|s| s.get(si))
                        .and_then(|it| it.submenu.as_ref())
                        .map(|ss| ss.len())
                        .unwrap_or(0);
                    if idx < len {
                        nh = idx as i32;
                    }
                }
                if nh != old {
                    self.sub_hover_shared.store(nh, Ordering::Relaxed);
                    panel_changed = true;
                }
            }
        } else if self.is_open() {
            // 既不在菜单栏也不在面板 → 收起（离开即收起）
            self.close_menu();
            base_changed = true;
            action = MenuBarHoverAction::Unregister;
        } else if self.hovered_item_index.is_some() {
            self.hovered_item_index = None;
            self.hovered_item_shared.store(-1, Ordering::Relaxed);
            panel_changed = true;
        }

        (base_changed, panel_changed, action)
    }

    pub fn get_menus(&self) -> &[MenuItem] {
        &self.menus
    }

    pub fn get_menu_count(&self) -> usize {
        self.menus.len()
    }
}

impl MenuBar {
    /// 创建下拉面板 Overlay 条目（展开时调用），source_id 为组件在 registry 中的 id
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let mi = self.open_menu_index.unwrap_or(0);
        let screen_bar_y = self.y - self.scroll_offset;
        let (px, _cy, pw, ph) = self
            .submenu_content_rect()
            .unwrap_or((self.x, screen_bar_y + self.height, SUBMENU_W, 0.0));
        let py = screen_bar_y + self.height;

        // 渲染所需状态快照（render_fn 需 'static，克隆子项列表；悬停经共享原子动态读取）
        let items = self.menus.get(mi).and_then(|m| m.submenu.clone()).unwrap_or_default();
        let hovered_item_shared = Arc::clone(&self.hovered_item_shared);
        let sub_hover_shared = Arc::clone(&self.sub_hover_shared);
        let light = self.light;

        // 级联二级面板快照：展开分支项及其子列表（随注册时 open_sub_index 固定，
        // 其变化由 handle_mouse_move/handle_click 触发重注册）
        let sub_snap: Option<(Vec<MenuItem>, f32)> = self.open_sub_index.and_then(|si| {
            items.get(si)
                .and_then(|it| it.submenu.clone())
                .filter(|s| !s.is_empty())
                .map(|subs| {
                    let sw = Self::panel_width(&subs);
                    (subs, sw)
                })
        });
        let sub_rect: Option<(f32, f32, f32, f32)> = match (&sub_snap, self.open_sub_index) {
            (Some((subs, sw)), Some(si)) => Some((
                px + pw,
                py + si as f32 * SUBMENU_ITEM_H,
                *sw,
                subs.len() as f32 * SUBMENU_ITEM_H,
            )),
            _ => None,
        };

        let sub_rect_for_render = sub_rect;
        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                let hovered = {
                    let v = hovered_item_shared.load(Ordering::Relaxed);
                    if v >= 0 { Some(v as usize) } else { None }
                };
                let palette = if light { light_palette() } else { dark_palette() };
                MenuBar::render_submenu_panel(render, px, py, pw, &items, hovered, &palette);
                if let (Some((sx, sy, _sw, _sh)), Some((subs, _))) = (sub_rect_for_render, &sub_snap) {
                    let sub_hovered = {
                        let v = sub_hover_shared.load(Ordering::Relaxed);
                        if v >= 0 { Some(v as usize) } else { None }
                    };
                    MenuBar::render_submenu_panel(render, sx, sy, _sw, subs, sub_hovered, &palette);
                }
            });

        let (bx, by, bw, bh) = (self.x, screen_bar_y, self.width, self.height);
        let sub_rect_for_click = sub_rect;
        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                let in_panel = mx >= px && mx <= px + pw && my >= py && my <= py + ph;
                let in_bar = mx >= bx && mx <= bx + bw && my >= by && my <= by + bh;
                let in_sub = sub_rect_for_click.map_or(false, |(sx, sy, sw, sh)| {
                    mx >= sx && mx <= sx + sw && my >= sy && my <= sy + sh
                });
                in_panel || in_bar || in_sub
            });

        // bounds 必须与 click_fn 同口径覆盖「面板 ∪ 级联面板 ∪ 菜单栏本体」：
        // overlay_hit_test 先用 bounds 粗筛再调 click_fn，若把菜单栏排除在 bounds 外，
        // 点菜单列会在 2.7「点击非 Overlay 区域时收起」分支被无条件 close_menu，
        // 表现为「移到文件→点击」只留 hover 高亮、面板秒收（BUG-003）。
        // 顶栏也交给 Overlay 命中路径，由同一个 handle_click 统一做切换/确认/收起。
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (px.min(bx), py.min(by), (px + pw).max(bx + bw), (py + ph).max(by + bh));
        if let Some((sx, sy, sw, sh)) = sub_rect {
            min_x = min_x.min(sx);
            min_y = min_y.min(sy);
            max_x = max_x.max(sx + sw);
            max_y = max_y.max(sy + sh);
        }
        let bounds = (min_x, min_y, max_x - min_x, max_y - min_y);

        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }

    /// 渲染下拉面板（Overlay 层，坐标为屏幕坐标）；panel_w 为自适应面板宽度，
    /// 勾选项前绘 ✓，含子菜单的分支项右侧绘 ▸。
    fn render_submenu_panel(render: &mut dyn Render, x: f32, y: f32, panel_w: f32, items: &[MenuItem], hovered_item: Option<usize>, pal: &MenuPalette) {
        let menu_width = panel_w;
        let item_height = SUBMENU_ITEM_H;
        let menu_height = (items.len() as f32) * item_height;

        let menu_rect = Rectangle::new(x as i32, y as i32, menu_width as i32, menu_height as i32);
        let menu_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(pal.panel_bg.clone()),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(menu_rect, menu_draw_attr)));

        let border_width = 1.0;
        let border_color = pal.panel_border.clone();
        let border_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(border_color),
            }),
            clip_mask: None,
            transform: None,
        };

        let top = Rectangle::new(x as i32, y as i32, menu_width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
        let bottom = Rectangle::new(x as i32, (y + menu_height - border_width) as i32, menu_width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
        let left = Rectangle::new(x as i32, y as i32, border_width as i32, menu_height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
        let right = Rectangle::new((x + menu_width - border_width) as i32, y as i32, border_width as i32, menu_height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        for (i, item) in items.iter().enumerate() {
            let item_y = y + (i as f32) * item_height;

            if item.item_type == MenuItemType::Separator {
                let sep = Rectangle::new((x + 5.0) as i32, (item_y + item_height / 2.0) as i32, (menu_width - 10.0) as i32, 1);
                let sep_draw_attr = DrawAttr {
                    stroke_attr: None,
                    fill_attr: Some(FillAttr {
                        color_style: ColorStyle::Color(pal.separator.clone()),
                    }),
                    clip_mask: None,
                    transform: None,
                };
                render.draw_shape(Shape::Rectangle(ShapeAttr(sep, sep_draw_attr)));
                continue;
            }

            let is_hovered = hovered_item == Some(i);
            if is_hovered {
                let item_rect = Rectangle::new(x as i32, item_y as i32, menu_width as i32, item_height as i32);
                let item_draw_attr = DrawAttr {
                    stroke_attr: None,
                    fill_attr: Some(FillAttr {
                        color_style: ColorStyle::Color(pal.item_hover_bg.clone()),
                    }),
                    clip_mask: None,
                    transform: None,
                };
                render.draw_shape(Shape::Rectangle(ShapeAttr(item_rect, item_draw_attr)));
            }

            let text_color = if item.enabled {
                pal.item_text.clone()
            } else {
                pal.item_disabled_text.clone()
            };
            // 勾选前缀（DSL checked:true）：项文字前画 ✓ 标记，文本右移 16px
            let mut text_x = x + 10.0;
            if item.checked {
                let check = Text::new((x + 6.0) as i32, (item_y + (item_height - 14.0) / 2.0) as i32, "✓".to_string())
                    .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let check_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(pal.item_text.clone())));
                render.draw_shape(Shape::Text(ShapeAttr(check, check_attr)));
                text_x += 16.0;
            }
            let text = Text::new(text_x as i32, (item_y + (item_height - 14.0) / 2.0) as i32, item.label.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));

            if let Some(shortcut) = &item.shortcut {
                let shortcut_x = x + menu_width - render.get_text_width(shortcut, 12.0) - 10.0;
                let shortcut_text = Text::new(shortcut_x as i32, (item_y + (item_height - 14.0) / 2.0) as i32, shortcut.clone())
                    .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
                let shortcut_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(pal.shortcut_text.clone())));
                render.draw_shape(Shape::Text(ShapeAttr(shortcut_text, shortcut_draw_attr)));
            }

            // 级联分支项右侧箭头 ▸（提示悬停展开子面板）
            if item.submenu.as_ref().map_or(false, |s| !s.is_empty()) {
                let arrow = Text::new((x + menu_width - 22.0) as i32, (item_y + (item_height - 14.0) / 2.0) as i32, "▸".to_string())
                    .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let arrow_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(pal.shortcut_text.clone())));
                render.draw_shape(Shape::Text(ShapeAttr(arrow, arrow_attr)));
            }
        }
    }

    pub fn render(&self, render: &mut dyn Render) {
        let pal = if self.light { light_palette() } else { dark_palette() };

        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(pal.bar_bg.clone()),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        let mut x_offset = self.x;
        for (i, menu) in self.menus.iter().enumerate() {
            let menu_width = self.menu_width(&menu.label);
            let is_open = self.open_menu_index == Some(i);
            let is_hovered = self.hovered_menu_index == Some(i);

            let menu_rect = Rectangle::new(x_offset as i32, self.y as i32, menu_width as i32, self.height as i32);
            let menu_color = if is_open || is_hovered {
                pal.bar_hover_bg.clone()
            } else {
                pal.bar_bg.clone()
            };
            let menu_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(menu_color),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(menu_rect, menu_draw_attr)));

            // 文字左内边距 = item_padding/2，垂直按字号居中。
            let text = Text::new((x_offset + self.item_padding / 2.0) as i32, (self.y + (self.height - self.font_size) / 2.0) as i32, menu.label.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), self.font_size));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(pal.bar_text.clone())));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));

            x_offset += menu_width;
        }

        let bottom_line = Rectangle::new(self.x as i32, (self.y + self.height - 1.0) as i32, self.width as i32, 1);
        let bottom_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(pal.bottom_line.clone()),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_line, bottom_draw_attr)));
    }
}

impl Clickable for MenuBar {
    fn on_click(&mut self) {}
    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Widget for MenuBar {
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }
    fn render(&self, render: &mut dyn Render) {
        MenuBar::render(self, render);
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

    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar_with_two_menus() -> MenuBar {
        let mut mb = MenuBar::new(0.0, 0.0, 400.0);
        mb.add_menu(MenuItem::new("File").with_submenu(vec![MenuItem::new("New"), MenuItem::new("Open")]));
        mb.add_menu(MenuItem::new("Edit").with_submenu(vec![MenuItem::new("Cut"), MenuItem::new("Copy")]));
        mb
    }

    #[test]
    fn hover_top_opens_submenu() {
        let mut mb = bar_with_two_menus();
        // "File" 列：menu_width=4*10+20=60，x∈[0,60]，y∈[0,30]
        let (base, _panel, action) = mb.handle_mouse_move(10.0, 15.0, 1);
        assert!(base, "展开应标记菜单栏重绘");
        assert!(matches!(action, MenuBarHoverAction::Register(_)), "滑过带子菜单的顶级项应注册下拉");
        assert_eq!(mb.open_menu_index, Some(0));
        assert!(mb.is_open());
    }

    #[test]
    fn hover_sibling_switches() {
        let mut mb = bar_with_two_menus();
        mb.handle_mouse_move(10.0, 15.0, 1); // 先展开 File(0)
        // "Edit" 列：x∈[60,120]
        let (_base, _panel, action) = mb.handle_mouse_move(80.0, 15.0, 1);
        assert!(matches!(action, MenuBarHoverAction::Register(_)), "滑过相邻顶级项应重注册切换");
        assert_eq!(mb.open_menu_index, Some(1));
    }

    #[test]
    fn hover_panel_keeps_open_and_highlights_item() {
        let mut mb = bar_with_two_menus();
        mb.handle_mouse_move(10.0, 15.0, 1); // 展开 File(0)，面板 y∈[30,30+2*25]
        // 面板内第一项 (x∈[0,150], y∈[30,55])
        let (_base, panel, action) = mb.handle_mouse_move(20.0, 40.0, 1);
        assert!(matches!(action, MenuBarHoverAction::None), "面板内不应改变 Overlay");
        assert!(panel, "子项悬停变化应标记面板重绘");
        assert_eq!(mb.open_menu_index, Some(0), "面板内保持展开");
        assert_eq!(mb.hovered_item_index, Some((0, 0)));
    }

    #[test]
    fn leaving_bar_and_panel_closes() {
        let mut mb = bar_with_two_menus();
        mb.handle_mouse_move(10.0, 15.0, 1); // 展开
        // 远离菜单栏与面板
        let (base, _panel, action) = mb.handle_mouse_move(350.0, 300.0, 1);
        assert!(matches!(action, MenuBarHoverAction::Unregister), "离开应收起");
        assert!(base);
        assert!(!mb.is_open());
    }

    #[test]
    fn hover_item_without_submenu_closes_open() {
        let mut mb = MenuBar::new(0.0, 0.0, 400.0);
        mb.add_menu(MenuItem::new("File").with_submenu(vec![MenuItem::new("New")]));
        mb.add_menu(MenuItem::new("Help")); // 无子菜单
        mb.handle_mouse_move(10.0, 15.0, 1); // 展开 File(0)
        // "Help" 列：File width=60，Help x∈[60,60+ (4*10+20)=120]
        let (_base, _panel, action) = mb.handle_mouse_move(80.0, 15.0, 1);
        assert!(matches!(action, MenuBarHoverAction::Unregister), "滑过无子菜单项应收起当前展开");
        assert!(!mb.is_open());
    }

    /// BUG-003 旁证：示例页 `menu_toolbar_api.ui` 的三个顶级菜单必须都带子项，
    /// 且逐项悬停都能展开。此测试钉住「首项 submenu 未丢」——真正的 BUG-003 根因在
    /// registry 的 overlay bounds / 点击路由（见 widget_trait 的同名回归测试）。
    #[test]
    fn dsl_menu_toolbar_first_menu_has_submenu_and_expands() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;

        let dsl = r#"MenuBar { id: "main_menu" width: match_parent height: 30px
            Menu { label: "文件"
                MenuItem { label: "新建" shortcut: "Ctrl+N" @click: "on_menu_new" }
                MenuItem { label: "打开" shortcut: "Ctrl+O" @click: "on_menu_open" }
                MenuSeparator { }
                MenuItem { label: "退出" shortcut: "Alt+F4" @click: "on_menu_exit" }
            }
            Menu { label: "编辑"
                MenuItem { label: "复制" @click: "on_menu_copy" }
                MenuItem { label: "粘贴" @click: "on_menu_paste" }
                MenuSeparator { }
                MenuItem { label: "高级查找" enabled: false }
            }
            Menu { label: "视图" }
        }"#;
        let comps = parse_layout(dsl);
        let layout = LayoutResult {
            id: comps[0].id, name: comps[0].tag.clone(),
            x: 0.0, y: 0.0, width: 600.0, height: 30.0, children: Vec::new(),
        };
        let ptr = create_widget(&comps[0], &layout, 1.0).expect("应建出 MenuBar");

        // 三个顶级菜单；文件/编辑各有 4 个子项，视图无子项。
        {
            let g = ptr.lock().unwrap();
            let mb = g.as_any().downcast_ref::<MenuBar>().unwrap();
            assert_eq!(mb.get_menu_count(), 3, "应解析出三个顶级菜单");
            let subs: Vec<usize> = mb.get_menus().iter().map(|m| m.submenu.as_ref().map(|s| s.len()).unwrap_or(0)).collect();
            assert_eq!(subs, vec![4, 4, 0], "首项「文件」不得丢子菜单: {:?}", subs);
        }

        // 逐一滑过「文件」「编辑」都应展开；视图无子项则保持收起。
        for idx in 0..2 {
            let mut g = ptr.lock().unwrap();
            let mb = g.as_any_mut().downcast_mut::<MenuBar>().unwrap();
            mb.close_menu();
            // 首项 x∈[0, w0]，次项从 w0 起；取各列中点的屏幕 y=15。
            let (mx, w0) = {
                let w_file = mb.menu_width("文件");
                (if idx == 0 { w_file / 2.0 } else { w_file + mb.menu_width("编辑") / 2.0 }, w_file)
            };
            let _ = w0;
            let (_base, _panel, action) = mb.handle_mouse_move(mx, 15.0, 1);
            assert!(matches!(action, MenuBarHoverAction::Register(_)), "菜单 {} 滑过应展开", idx);
            assert_eq!(mb.open_menu_index, Some(idx), "菜单 {} 应处于展开态", idx);
        }
    }
}
