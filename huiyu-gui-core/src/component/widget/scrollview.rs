//! ScrollView 滚动容器组件模块
//! 支持将内容模板（单页）垂直排布，当内容高度超过容器时显示垂直滚动条，
//! 并提供滚轮滚动、滑块拖拽、轨道点击跳转等交互。
//! 实现复用了 TabControl 的模板布局 / 内容缓存 / 交互转发机制。

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};

use crate::component::widget::widget_trait::{Widget, Clickable, WidgetPtr};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// 滚动条独占列宽（像素）。滚动条绘制在该独立列内，不再覆盖内容。
const SCROLLBAR_W: f32 = 10.0;
/// 滚动条列与内容区之间的内边距
const SCROLLBAR_PAD: f32 = 2.0;

/// 缓存的布局位置信息
struct CachedLayout {
    /// 计算布局时的容器宽度（用于判断是否需要重新计算）
    width: f32,
    /// 计算布局时的容器高度
    height: f32,
    /// 每个子组件的 (x, y, width, height, component_id)
    positions: Vec<(f32, f32, f32, f32, u64)>,
}

/// 缓存的子组件信息
struct CachedWidget {
    /// 组件在模板中的 id（用于匹配）
    template_id: u64,
    /// 组件 tag
    tag: String,
    /// widget 实例
    widget: WidgetPtr,
    /// @click 回调 handler 名称
    click_handler: Option<String>,
    /// 缓存的 x 坐标
    x: f32,
    /// 缓存的 y 坐标
    y: f32,
    /// 缓存的宽度
    width: f32,
    /// 缓存的高度
    height: f32,
}

/// ScrollView 滚动容器组件
/// 将内容模板垂直堆叠，超出容器高度时显示垂直滚动条并支持滚动
pub struct ScrollView {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// 垂直滚动偏移
    pub scroll_offset: f32,
    /// 内容实际总高度（用于判断是否需要滚动条及计算滚动范围）
    pub content_total_height: Cell<f32>,
    /// 是否正在拖拽滚动条滑块
    pub is_thumb_dragging: bool,
    /// 滑块拖拽抓取偏移（鼠标按下处距离滑块顶部的距离）
    pub thumb_drag_grab_offset: f32,

    /// 背景颜色
    pub background_color: Option<Color>,
    /// 边框颜色
    pub border_color: Option<String>,
    /// 边框宽度
    pub border_width: Option<f32>,
    /// 边框圆角
    pub border_radius: f32,
    /// 是否获得焦点
    pub is_focused: bool,

    /// 内容模板（来自 UI 文件中的子组件，会被包装成 VLayout 以复用布局机制）
    content_template: RefCell<Option<Component>>,
    /// 缓存的子组件列表（交互+非交互），避免每帧 create_widget
    cached_widgets: RefCell<Vec<CachedWidget>>,
    /// 按 template_id 索引的缓存 map，加速查找
    cached_widget_map: RefCell<HashMap<u64, WidgetPtr>>,
    /// 缓存的布局位置（避免每帧重新计算）
    cached_layout: RefCell<Option<CachedLayout>>,
}

impl ScrollView {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            scroll_offset: 0.0,
            content_total_height: Cell::new(0.0),
            is_thumb_dragging: false,
            thumb_drag_grab_offset: 0.0,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 0.0,
            is_focused: false,
            content_template: RefCell::new(None),
            cached_widgets: RefCell::new(Vec::new()),
            cached_widget_map: RefCell::new(HashMap::new()),
            cached_layout: RefCell::new(None),
        }
    }

    /// 设置内容模板
    pub fn set_content_template(&mut self, template: Option<Component>) {
        *self.content_template.borrow_mut() = template;
        self.cached_layout.replace(None);
        // 模板变化时清空缓存，下次渲染重新创建
        self.cached_widgets.borrow_mut().clear();
        self.cached_widget_map.borrow_mut().clear();
    }

    /// 内容区宽度（不含最右侧滚动条独占列）
    fn inner_width(&self) -> f32 {
        (self.width - SCROLLBAR_W).max(0.0)
    }

    /// 检查光标是否在容器范围内（含滚动条列，确保点击滚动条能响应）
    pub fn is_inside(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }

    /// 确保内容 widget 已创建（缓存，避免每帧重建）
    pub fn ensure_content_widgets(&self) {
        if !self.cached_widgets.borrow().is_empty() {
            return;
        }
        let template = match self.content_template.borrow().clone() {
            Some(t) => t,
            None => return,
        };
        let cached = self.collect_all_widgets(&template, self.x, self.y, self.width, self.height);
        let mut map = HashMap::new();
        for c in &cached {
            map.insert(c.template_id, c.widget.clone());
        }
        *self.cached_widgets.borrow_mut() = cached;
        *self.cached_widget_map.borrow_mut() = map;
    }

    /// 计算/刷新布局（并更新 content_total_height），尺寸变化时自动重算
    fn prepare_layout(&self) {
        let template = match self.content_template.borrow().clone() {
            Some(t) => t,
            None => return,
        };
        let need_recalc = match &*self.cached_layout.borrow() {
            Some(layout) => {
                (layout.width - self.width).abs() > 1.0
                    || (layout.height - self.height).abs() > 1.0
            }
            None => true,
        };
        if need_recalc {
            let positions = self.calc_layout_positions(&template);
            // 计算内容总高度 = 最底部叶子底部 - 容器顶部
            let mut max_bottom = self.y;
            for &(_x, y, _w, h, _id) in &positions {
                let bottom = y + h;
                if bottom > max_bottom {
                    max_bottom = bottom;
                }
            }
            let total = (max_bottom - self.y).max(0.0);
            self.content_total_height.set(total);
            *self.cached_layout.borrow_mut() = Some(CachedLayout {
                width: self.width,
                height: self.height,
                positions,
            });
            // 注：scroll_offset 的收紧在 &mut 方法（handle_scroll/handle_thumb_drag/track_click）中处理
        }
    }

    /// 递归收集容器模板中的所有叶子子组件（交互+非交互），缓存避免每帧 create_widget
    fn collect_all_widgets(&self, template: &Component, x: f32, y: f32, width: f32, height: f32) -> Vec<CachedWidget> {
        let mut widgets = Vec::new();

        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            for (child_x, child_w, child_h, child) in child_positions {
                widgets.extend(self.collect_all_widgets(child, child_x, y, child_w, child_h));
            }
        } else if template.tag == "VLayout" {
            let mut child_y = y;
            let mut fixed_height = 0.0f32;
            let mut total_weight = 0.0f32;
            let space = self.get_attr_px(template, "space").unwrap_or(0.0);
            for child in &template.children {
                if self.is_match_parent(child, "height") {
                } else if let Some(w) = self.get_attr_weight(child, "weight") {
                    total_weight += w;
                } else {
                    fixed_height += self.get_attr_px(child, "height").unwrap_or(0.0);
                }
            }
            let weight_available = (height - fixed_height - space * (if template.children.len() > 0 { template.children.len() - 1 } else { 0 }) as f32).max(0.0);
            for (i, child) in template.children.iter().enumerate() {
                let child_w = if self.is_match_parent(child, "width") {
                    width
                } else {
                    self.get_attr_px(child, "width").unwrap_or(width)
                };
                let child_h = if self.is_match_parent(child, "height") {
                    height
                } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                    if total_weight > 0.0 { weight_available * weight / total_weight } else { 0.0 }
                } else {
                    // 未显式指定高度时按内容自然高度（wrap_content），避免默认填满容器
                    self.compute_natural_height(child, child_w)
                };
                widgets.extend(self.collect_all_widgets(child, x, child_y, child_w, child_h));
                child_y += child_h + if i < template.children.len() - 1 { space } else { 0.0 };
            }
        } else {
            // 叶子组件：创建并缓存
            if let Some(w) = self.create_single_widget(template, x, y, width, height) {
                let click_handler = template.attributes.get("@click")
                    .and_then(|v| match v {
                        AttrValue::String(s) => Some(s.clone()),
                        _ => None,
                    });
                widgets.push(CachedWidget {
                    template_id: template.id,
                    tag: template.tag.clone(),
                    widget: w,
                    click_handler,
                    x, y, width, height,
                });
            }
        }

        widgets
    }

    /// 计算模板中所有叶子组件的布局位置
    fn calc_layout_positions(&self, template: &Component) -> Vec<(f32, f32, f32, f32, u64)> {
        let mut positions = Vec::new();
        self.collect_layout_positions(template, self.x, self.y, self.inner_width(), self.height, &mut positions);
        positions
    }

    /// 递归收集布局位置
    fn collect_layout_positions(&self, template: &Component, x: f32, y: f32, width: f32, height: f32, positions: &mut Vec<(f32, f32, f32, f32, u64)>) {
        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            for (child_x, child_w, child_h, child) in child_positions {
                self.collect_layout_positions(child, child_x, y, child_w, child_h, positions);
            }
        } else if template.tag == "VLayout" {
            let mut child_y = y;
            let mut fixed_height = 0.0f32;
            let mut total_weight = 0.0f32;
            let space = self.get_attr_px(template, "space").unwrap_or(0.0);
            for child in &template.children {
                if self.is_match_parent(child, "height") {
                    // match_parent 高度不占固定空间
                } else if let Some(w) = self.get_attr_weight(child, "weight") {
                    total_weight += w;
                } else {
                    fixed_height += self.get_attr_px(child, "height").unwrap_or(0.0);
                }
            }
            let weight_available = (height - fixed_height - space * (if template.children.len() > 0 { template.children.len() - 1 } else { 0 }) as f32).max(0.0);
            for (i, child) in template.children.iter().enumerate() {
                let child_w = if self.is_match_parent(child, "width") {
                    width
                } else {
                    self.get_attr_px(child, "width").unwrap_or(width)
                };
                let child_h = if self.is_match_parent(child, "height") {
                    height
                } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                    if total_weight > 0.0 { weight_available * weight / total_weight } else { 0.0 }
                } else {
                    // 未显式指定高度时按内容自然高度（wrap_content），避免默认填满容器
                    self.compute_natural_height(child, child_w)
                };
                self.collect_layout_positions(child, x, child_y, child_w, child_h, positions);
                child_y += child_h + if i < template.children.len() - 1 { space } else { 0.0 };
            }
        } else {
            // 叶子组件
            positions.push((x, y, width, height, template.id));
        }
    }

    /// 创建单个 widget
    fn create_single_widget(&self, component: &Component, x: f32, y: f32, width: f32, height: f32) -> Option<WidgetPtr> {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;

        let layout = LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x, y, width, height,
            children: Vec::new(),
        };
        create_widget(component, &layout, 1.0)
    }

    /// 通过 component id 在缓存中查找 widget 实例
    /// 用于外部（如数据绑定）查找 ScrollView 内部的 List/Tree/Table 等组件
    pub fn find_widget_by_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        if let Some(widget_ptr) = self.cached_widget_map.borrow().get(&widget_id) {
            return Some(widget_ptr.clone());
        }
        // 缓存为空，先创建再查找
        self.ensure_content_widgets();
        self.cached_widget_map.borrow().get(&widget_id).cloned()
    }

    /// 从 cached_widgets 中查找所有可交互 widget（用于事件处理）
    fn find_interactive_widgets(&self) -> Vec<WidgetPtr> {
        self.cached_widgets.borrow().iter()
            .filter(|c| self.is_interactive_tag(&c.tag))
            .map(|c| c.widget.clone())
            .collect()
    }

    fn is_interactive_tag(&self, tag: &str) -> bool {
        matches!(tag,
            "Splitter" | "Slider" | "Calendar" | "Collapse" |
            "List" | "Tree" | "Table" | "CheckBox" | "Switch" |
            "RadioGroup" | "Input" | "TextArea" | "Select" | "Button"
        )
    }

    // ======================== 滚动条 ========================

    /// 计算滚动条几何信息
    /// 返回 (scrollbar_x, thumb_y, thumb_h, track_h)
    /// 内容未溢出时返回 None
    fn scrollbar_geometry(&self) -> Option<(f32, f32, f32, f32)> {
        let content_h = self.height;
        let total = self.content_total_height.get();
        if total <= content_h || content_h <= 0.0 {
            return None;
        }
        // 滚动条独占最右侧 SCROLLBAR_W 列，使用独立列宽，不再覆盖内容
        let scrollbar_x = self.x + self.width - SCROLLBAR_W + SCROLLBAR_PAD;
        let scrollbar_width = SCROLLBAR_W - SCROLLBAR_PAD * 2.0;
        let track_y = self.y + 2.0;
        let track_h = content_h - 4.0;
        let thumb_h = (content_h / total * track_h).max(20.0);
        let max_scroll = (total - content_h).max(0.0);
        let thumb_y = track_y + if max_scroll > 0.0 {
            (self.scroll_offset / max_scroll) * (track_h - thumb_h)
        } else {
            0.0
        };
        Some((scrollbar_x, thumb_y, thumb_h, track_h))
    }

    /// 处理滚动（delta 为已缩放的滚动量，正值向下滚动）
    pub fn handle_scroll(&mut self, delta: f32) {
        self.prepare_layout();
        let content_h = self.height;
        let total = self.content_total_height.get();
        let max_scroll = (total - content_h).max(0.0);
        self.scroll_offset = (self.scroll_offset + delta).clamp(0.0, max_scroll);
    }

    /// 处理滚轮，优先转发给内部 List/Tree/Table/TextArea，否则自身滚动
    /// delta 为已由上层缩放好的滚动量
    pub fn handle_content_wheel(&mut self, mx: f32, my: f32, delta: f32) -> bool {
        self.prepare_layout();
        if self.forward_wheel_to_inner(mx, my, delta) {
            return true;
        }
        self.handle_scroll(delta);
        true
    }

    /// 将滚轮事件转发给光标所在位置的内部可滚动组件
    fn forward_wheel_to_inner(&mut self, mx: f32, my: f32, delta: f32) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                // 子组件位置为窗口坐标（布局时由 ScrollView 减去 scroll_offset 设置），
                // 因此这里直接用窗口坐标 my 与子组件窗口坐标 wy 比较，避免坐标系不一致
                // 导致滚动后命中判定偏移、内部可滚动组件接收不到滚轮（表现为"有时不反应"）。
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                if mx >= wx && mx <= wx + ww && my >= wy && my <= wy + wh {
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        list.scroll_by(delta);
                        return true;
                    }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        tree.scroll_by(delta);
                        return true;
                    }
                    if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                        table.scroll_by(delta);
                        return true;
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        textarea.scroll_y = (textarea.scroll_y - delta).max(0.0);
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 点击空轨道：滑块中心跳到光标处
    fn handle_track_click(&mut self, my: f32) {
        if let Some((_x, _thumb_y, thumb_h, track_h)) = self.scrollbar_geometry() {
            let content_h = self.height;
            let total = self.content_total_height.get();
            let max_scroll = (total - content_h).max(0.0);
            let track_y = self.y + 2.0;
            let usable = (track_h - thumb_h).max(1.0);
            let ratio = ((my - track_y - thumb_h / 2.0) / usable).clamp(0.0, 1.0);
            self.scroll_offset = ratio * max_scroll;
        }
    }

    /// 滑块拖拽：根据鼠标 y 更新滚动偏移
    pub fn handle_thumb_drag(&mut self, my: f32) {
        if !self.is_thumb_dragging {
            return;
        }
        if let Some((_x, _thumb_y, thumb_h, track_h)) = self.scrollbar_geometry() {
            let content_h = self.height;
            let total = self.content_total_height.get();
            let max_scroll = (total - content_h).max(0.0);
            let track_y = self.y + 2.0;
            let usable = (track_h - thumb_h).max(1.0);
            let ratio = ((my - track_y - self.thumb_drag_grab_offset) / usable).clamp(0.0, 1.0);
            self.scroll_offset = ratio * max_scroll;
        }
    }

    // ======================== 交互转发 ========================

    /// 处理内容区域的鼠标点击
    /// 返回 Some(handler_name) 表示点击了带 @click 的组件，None 表示未命中
    pub fn handle_content_click(&mut self, mx: f32, my: f32) -> Option<String> {
        if !self.is_inside(mx, my) {
            return None;
        }

        // 滚动条交互优先（命中整个滚动条独占列，体验更宽松）
        let sb_col_x = self.x + self.width - SCROLLBAR_W;
        if mx >= sb_col_x && mx <= sb_col_x + SCROLLBAR_W {
            if let Some((sb_x, _thumb_y, _thumb_h, _track_h)) = self.scrollbar_geometry() {
                let _ = sb_x;
                let thumb_y = scrollbar_thumb_y(self);
                let thumb_h = scrollbar_thumb_h(self);
                if my >= thumb_y && my <= thumb_y + thumb_h {
                    // 点击滑块 -> 开始拖拽
                    self.is_thumb_dragging = true;
                    self.thumb_drag_grab_offset = my - thumb_y;
                    return Some(String::new());
                } else {
                    // 点击空轨道 -> 滑块中心跳到光标处
                    self.handle_track_click(my);
                    return Some(String::new());
                }
            }
        }

        self.ensure_content_widgets();
        let adjusted_y = my + self.scroll_offset;

        // 统一使用 find_interactive_widgets()
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                if mx >= wx && mx <= wx + ww && adjusted_y >= wy && adjusted_y <= wy + wh {
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        use crate::operation::clickable::Clickable;
                        if splitter.handle_mouse_click(mx, adjusted_y) {
                            return Some(String::new());
                        }
                    }
                    if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                        if calendar.handle_click(mx, adjusted_y).is_some() {
                            return Some(String::new());
                        }
                    }
                    if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>() {
                        if collapse.handle_click(mx, adjusted_y).is_some() {
                            return Some(String::new());
                        }
                    }
                    if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                        checkbox.toggle();
                        return Some(String::new());
                    }
                    if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                        use crate::operation::clickable::Clickable;
                        radio.handle_mouse_click(mx, adjusted_y);
                        return Some(String::new());
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        use crate::operation::clickable::Clickable;
                        if slider.handle_mouse_click(mx, adjusted_y) {
                            return Some(String::new());
                        }
                    }
                    if let Some(switch) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                        switch.toggle();
                        return Some(String::new());
                    }
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        list.handle_mouse_pressed(mx, adjusted_y);
                        return Some(String::new());
                    }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        tree.handle_mouse_pressed(mx, adjusted_y);
                        return Some(String::new());
                    }
                    if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        btn.is_pressed = true;
                        let handler = self.find_click_handler_for_button(btn);
                        return Some(handler.unwrap_or_default());
                    }
                }
            }
        }
        None
    }

    /// 在 cached_widgets 中查找 Button 的 @click handler（不加锁，使用缓存位置匹配）
    fn find_click_handler_for_button(&self, btn: &crate::component::widget::button::Button) -> Option<String> {
        let (bx, by) = btn.get_position();
        let (bw, bh) = btn.get_size();
        for cw in self.cached_widgets.borrow().iter() {
            if cw.tag != "Button" {
                continue;
            }
            if (cw.x - bx).abs() < 1.0 && (cw.y - by).abs() < 1.0 && (cw.width - bw).abs() < 1.0 && (cw.height - bh).abs() < 1.0 {
                return cw.click_handler.clone();
            }
        }
        None
    }

    /// 处理内容区域的鼠标移动，返回是否有状态变化需要重绘
    /// 包含：拖拽中（Splitter/Slider）直接转发 + 普通 hover 处理
    pub fn handle_content_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_inside(mx, my) {
            return false;
        }

        let adjusted_y = my + self.scroll_offset;
        let interactive = self.find_interactive_widgets();
        let mut changed = false;

        // 1. 先检查是否有正在拖拽的组件（Splitter/Slider），拖拽时不做 bounds 检查
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.is_dragging {
                        use crate::operation::hoverable::Hoverable;
                        let old_ratio = splitter.split_ratio;
                        splitter.handle_mouse_move(mx, adjusted_y);
                        if (old_ratio - splitter.split_ratio).abs() > 0.001 {
                            changed = true;
                        }
                        continue;
                    }
                }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    if slider.is_dragging {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = slider.is_hovered;
                        slider.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != slider.is_hovered {
                            changed = true;
                        }
                        continue;
                    }
                }
            }
        }
        if changed {
            return true;
        }

        // 2. 正常处理 hover
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                let in_bounds = mx >= wx && mx <= wx + ww && adjusted_y >= wy && adjusted_y <= wy + wh;
                if in_bounds {
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = splitter.is_hovered;
                        splitter.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != splitter.is_hovered {
                            changed = true;
                        }
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = slider.is_hovered;
                        slider.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != slider.is_hovered {
                            changed = true;
                        }
                    }
                    if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        let was_hovered = btn.is_hovered;
                        btn.is_hovered = true;
                        btn.is_pressed = false;
                        if was_hovered != btn.is_hovered {
                            changed = true;
                        }
                    }
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = list.is_hovered();
                        list.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != list.is_hovered() {
                            changed = true;
                        }
                    }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = tree.is_hovered();
                        tree.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != tree.is_hovered() {
                            changed = true;
                        }
                    }
                } else {
                    if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        let was_hovered = btn.is_hovered;
                        btn.is_hovered = false;
                        btn.is_pressed = false;
                        if was_hovered {
                            changed = true;
                        }
                    }
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        use crate::operation::hoverable::Hoverable;
                        if list.is_hovered() {
                            list.clear_hover();
                            changed = true;
                        }
                    }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        use crate::operation::hoverable::Hoverable;
                        if tree.is_hovered() {
                            tree.clear_hover();
                            changed = true;
                        }
                    }
                }
            }
        }
        changed
    }

    /// 处理鼠标释放（结束滑块拖拽 + 转发到 child Splitter/Slider）
    pub fn handle_mouse_release(&mut self) -> bool {
        let was_dragging = self.is_thumb_dragging;
        self.is_thumb_dragging = false;

        let mut any_released = was_dragging;
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.is_dragging {
                        use crate::operation::clickable::Clickable;
                        splitter.handle_mouse_release();
                        any_released = true;
                    }
                }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    if slider.is_dragging {
                        use crate::operation::clickable::Clickable;
                        slider.handle_mouse_release();
                        any_released = true;
                    }
                }
            }
        }
        any_released
    }

    /// 转发字符输入到内容组件（Input/TextArea 等）
    pub fn handle_char_input(&mut self, c: char) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        input.insert_char(c);
                        return true;
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && !textarea.is_readonly {
                        if c == '\n' || c == '\r' {
                            textarea.insert_newline();
                        } else {
                            textarea.insert_char(c);
                        }
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 转发按键事件到内容组件
    pub fn handle_key_event(&mut self, key: &str) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        let handled = match key {
                            "Backspace" => { input.backspace(); true }
                            "Delete" => { input.delete(); true }
                            "ArrowLeft" => { input.move_cursor_left(); true }
                            "ArrowRight" => { input.move_cursor_right(); true }
                            "Home" => { input.move_cursor_home(); true }
                            "End" => { input.move_cursor_end(); true }
                            _ => false,
                        };
                        if handled { return true; }
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && !textarea.is_readonly {
                        let handled = match key {
                            "Backspace" => { textarea.backspace(); true }
                            "Delete" => { textarea.delete(); true }
                            "ArrowLeft" => { textarea.move_cursor_left(); true }
                            "ArrowRight" => { textarea.move_cursor_right(); true }
                            "ArrowUp" => { textarea.move_cursor_up(); true }
                            "ArrowDown" => { textarea.move_cursor_down(); true }
                            "Home" => { textarea.move_cursor_home(); true }
                            "End" => { textarea.move_cursor_end(); true }
                            "Enter" => { textarea.insert_newline(); true }
                            _ => false,
                        };
                        if handled { return true; }
                    }
                }
            }
        }
        false
    }

    /// 转发 IME 预编辑到内容组件
    pub fn handle_ime_preedit(&mut self, text: &str) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        input.set_ime_preedit(Some(text.to_string()));
                        return true;
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        textarea.set_ime_preedit(Some(text.to_string()));
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 转发 IME 提交到内容组件
    pub fn handle_ime_commit(&mut self, text: &str) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        input.commit_ime_text(text);
                        return true;
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && !textarea.is_readonly {
                        textarea.commit_ime_text(text);
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 检查内容组件中是否有聚焦的输入控件
    pub fn has_focused_input(&self) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        return true;
                    }
                }
                if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 清除内容中 Input/TextArea 的焦点和 hover 状态
    pub fn clear_input_focus(&self) -> bool {
        let mut any_changed = false;
        for c in self.cached_widgets.borrow().iter() {
            if let Ok(mut w) = c.widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused { input.set_focused(false); any_changed = true; }
                    if input.is_hovered { input.is_hovered = false; any_changed = true; }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused { textarea.set_focused(false); any_changed = true; }
                    if textarea.is_hovered { textarea.is_hovered = false; any_changed = true; }
                }
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    if select.is_focused { select.is_focused = false; any_changed = true; }
                    if select.is_hovered { select.is_hovered = false; any_changed = true; }
                }
                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if button.is_hovered { button.is_hovered = false; any_changed = true; }
                }
            }
        }
        any_changed
    }

    /// 转发光标闪烁到内容组件
    pub fn tick_cursor(&self) -> bool {
        let interactive = self.find_interactive_widgets();
        let mut any_changed = false;
        for widget_ptr in &interactive {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if input.tick_cursor() {
                        any_changed = true;
                    }
                }
                if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    if textarea.tick_cursor() {
                        any_changed = true;
                    }
                }
            }
        }
        any_changed
    }

    /// 转发滚动偏移更新到内容组件
    pub fn update_scroll_offsets(&self, render: &mut dyn Render) {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        input.update_scroll_offset(render);
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        textarea.scroll_y = textarea.update_scroll(render);
                    }
                }
            }
        }
    }

    // ========== 模板辅助方法（与 Tab/List/Tree 一致） ==========

    fn get_attr_px(&self, component: &Component, key: &str) -> Option<f32> {
        component.attributes.get(key).and_then(|v| match v {
            AttrValue::Number(n, unit) => {
                let unit_str = unit.as_deref();
                Some(match unit_str {
                    Some("hx") => *n,
                    Some("dp") => n * 96.0 / 160.0,
                    Some("pt") => n * 96.0 / 72.0,
                    Some("px") => *n,
                    _ => *n,
                })
            }
            _ => None,
        })
    }

    fn is_match_parent(&self, component: &Component, key: &str) -> bool {
        matches!(component.attributes.get(key), Some(AttrValue::MatchParent))
    }

    fn get_attr_weight(&self, component: &Component, key: &str) -> Option<f32> {
        component.attributes.get(key).and_then(|v| match v {
            AttrValue::Weight(n) => Some(*n as f32),
            _ => None,
        })
    }

    /// 计算子组件在滚动容器内的布局宽度（match_parent 填满内容区，否则用显式宽度）
    fn child_layout_width(&self, child: &Component) -> f32 {
        if self.is_match_parent(child, "width") {
            self.inner_width()
        } else {
            self.get_attr_px(child, "width").unwrap_or(self.inner_width())
        }
    }

    /// 计算组件的自然高度（用于滚动容器内未显式指定高度的子组件）
    /// 优先级：显式 px 高度 > wrap_content/自动时的内容自然高度
    /// 递归：VLayout 累加子项高度 + spacing，HLayout/BoxLayout 取子项最大高度
    fn compute_natural_height(&self, c: &Component, width: f32) -> f32 {
        // match_parent 高度由调用方分支处理，这里不介入
        if let Some(h) = self.get_attr_px(c, "height") {
            return h;
        }
        match c.tag.as_str() {
            "VLayout" => {
                let space = self.get_attr_px(c, "space").unwrap_or(0.0);
                let n = c.children.len();
                let mut total = 0.0f32;
                for (i, ch) in c.children.iter().enumerate() {
                    total += self.compute_natural_height(ch, self.child_layout_width(ch));
                    if i + 1 < n {
                        total += space;
                    }
                }
                total
            }
            "HLayout" | "BoxLayout" => c.children.iter()
                .map(|ch| self.compute_natural_height(ch, self.child_layout_width(ch)))
                .fold(0.0f32, f32::max),
            "Collapse" => {
                let mut total = 0.0f32;
                for item in &c.children {
                    total += self.get_attr_px(item, "height").unwrap_or(36.0);
                    let open = match item.attributes.get("expanded") {
                        Some(AttrValue::Bool(b)) => *b,
                        _ => false,
                    };
                    if open {
                        total += self.get_attr_px(item, "content-height").unwrap_or(64.0);
                    }
                }
                total.max(36.0)
            }
            _ => {
                // 其它叶子控件：若无显式高度，使用一个保守的默认自然高度
                let _ = width;
                40.0
            }
        }
    }

    /// 计算 HLayout 中每个子组件的水平位置和宽度
    fn calc_hlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        item_x: f32,
        _item_y: f32,
        item_w: f32,
        item_h: f32,
    ) -> Vec<(f32, f32, f32, &'a Component)> {
        let mut positions = Vec::new();
        let mut x_offset = 0.0f32;
        let mut match_parent_count = 0usize;
        let mut total_weight = 0.0f32;

        for child in &layout.children {
            if self.is_match_parent(child, "width") {
                match_parent_count += 1;
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                total_weight += weight;
            } else {
                let w = self.get_attr_px(child, "width").unwrap_or(80.0);
                x_offset += w;
            }
        }

        let remaining_width = (item_w - x_offset).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        let mut x_offset = 0.0f32;
        for child in &layout.children {
            let w = if self.is_match_parent(child, "width") {
                match_parent_width
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                if total_weight > 0.0 { remaining_width * weight / total_weight } else { 0.0 }
            } else {
                self.get_attr_px(child, "width").unwrap_or(80.0)
            };
            let h = if self.is_match_parent(child, "height") {
                item_h
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_h)
            };

            positions.push((item_x + x_offset, w, h, child));
            x_offset += w;
        }
        positions
    }

    // ========== 渲染辅助方法 ==========

    /// 绘制边框
    fn draw_border(&self, render: &mut dyn Render) {
        use crate::component::widget::widget_trait::parse_color;
        let theme = crate::theme::get_theme();

        let actual_border_width = self.border_width.unwrap_or(1.0);
        let border_color = if let Some(ref color) = self.border_color {
            parse_color(color).unwrap_or(theme.border_color)
        } else if self.is_focused {
            theme.border_focused_color
        } else {
            theme.border_color
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let border_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
        } else {
            let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
            let bottom = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
            let left = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr)));
            let right = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
        }
    }

    /// 渲染内容模板（使用缓存的布局位置，应用滚动偏移，并在裁剪区内）
    fn render_template_content(&self, render: &mut dyn Render) {
        self.prepare_layout();

        let positions: Vec<(f32, f32, f32, f32, u64)> = {
            let guard = self.cached_layout.borrow();
            match &*guard {
                Some(l) => l.positions.clone(),
                None => return,
            }
        };
        let cached_widget_map = self.cached_widget_map.borrow();
        // 视口范围（逻辑像素）：仅重绘与视口相交的子组件，避免滚动时
        // 对视口外（已滚出）的子组件也执行完整 render（含文本光栅化），提升滚动性能。
        let view_top = self.y;
        let view_bottom = self.y + self.height;
        for &(x, y, w, h, comp_id) in &positions {
            // 子组件经滚动偏移后的实际可见位置
            let sy = y - self.scroll_offset;
            // 完全在视口上方或下方则跳过
            if sy + h < view_top || sy > view_bottom {
                continue;
            }
            if let Some(widget_ptr) = cached_widget_map.get(&comp_id) {
                if let Ok(mut widget) = widget_ptr.lock() {
                    let (ww, wh) = widget.get_size();
                    let (wx, wy) = widget.get_position();
                    // 位置/尺寸变化时重置为布局位置
                    if (wx - x).abs() > 0.5 || (wy - y).abs() > 0.5
                        || (ww - w).abs() > 1.0 || (wh - h).abs() > 1.0 {
                        widget.set_position(x, y);
                        widget.set_size(w, h);
                    }
                    // 应用滚动偏移渲染到 y - scroll_offset，渲染完成后恢复到布局位置
                    widget.set_position(x, y - self.scroll_offset);
                    widget.render(render);
                    widget.set_position(x, y);
                }
            }
        }
    }

    /// 渲染滚动条（仅在最右侧 SCROLLBAR_W 独占列内局部清除并重绘，不影响内容）
    fn render_scrollbar(&self, render: &mut dyn Render) {
        let sb_col_x = (self.x + self.width - SCROLLBAR_W) as i32;
        let sb_col_w = SCROLLBAR_W as u32;
        // 局部清除滚动条列，避免滚动时整块重绘或污染邻居内容
        render.clear_rect(sb_col_x, self.y as i32, sb_col_w, self.height as u32);

        if let Some((sb_x, thumb_y, thumb_h, _track_h)) = self.scrollbar_geometry() {
            let track_y = (self.y + 2.0) as i32;
            let track_h = (self.height - 4.0) as i32;
            let sb_w = (SCROLLBAR_W - SCROLLBAR_PAD * 2.0) as i32;
            let track_rect = Rectangle::new(sb_x as i32, track_y, sb_w, track_h);
            render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(80, 80, 90, 80)))))));
            let thumb_rect = Rectangle::new(sb_x as i32, thumb_y as i32, sb_w, thumb_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(thumb_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(120, 120, 130)))))));
        }
    }
}

// ======================== Widget trait 实现 ========================

impl Widget for ScrollView {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 内容区宽度（不含最右侧滚动条独占列），避免清空/重绘时覆盖不该覆盖的内容
        let inner_w = self.inner_width();

        // 仅清空内容区，滚动条列在 render_scrollbar 内单独局部清除
        render.clear_rect(self.x as i32, self.y as i32, inner_w as u32, self.height as u32);

        // 容器背景（限定内容区）
        let bg = if let Some(ref bg) = self.background_color {
            *bg
        } else {
            theme.surface_color
        };
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, inner_w as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));

        self.draw_border(render);

        // 渲染内容模板（裁剪 + 滚动偏移），裁剪区限定在内容区，不越界
        self.ensure_content_widgets();
        if self.content_template.borrow().is_some() {
            render.push_clip(self.x as i32, self.y as i32, inner_w as u32, self.height as u32);
            self.render_template_content(render);
            render.pop_clip();
        }

        // 绘制滚动条（仅在滚动条独占列内局部更新）
        self.render_scrollbar(render);
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        if (self.width - width).abs() > 1.0 || (self.height - height).abs() > 1.0 {
            self.width = width;
            self.height = height;
            // 尺寸变化时清除缓存布局，避免使用过时的布局数据
            self.cached_layout.take();
        }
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }
}

// ======================== Clickable trait 实现 ========================

impl Clickable for ScrollView {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

// ====================== Helpers（避免借用冲突） ======================

/// 读取当前滚动条滑块 y（在 scrollbar_geometry 之外使用）
fn scrollbar_thumb_y(owner: &ScrollView) -> f32 {
    match owner.scrollbar_geometry() {
        Some((_x, thumb_y, _thumb_h, _track_h)) => thumb_y,
        None => owner.y,
    }
}

/// 读取当前滚动条滑块高度
fn scrollbar_thumb_h(owner: &ScrollView) -> f32 {
    match owner.scrollbar_geometry() {
        Some((_x, _thumb_y, thumb_h, _track_h)) => thumb_h,
        None => 0.0,
    }
}