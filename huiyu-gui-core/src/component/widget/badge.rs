//! 徽标控件模块
//! 提供参照 Element UI Badge 实现的徽标组件：
//! 包裹任意内容（子组件），并在内容右上角显示标记（数字/文字/小圆点）。
//!
//! 徽标内部自行渲染子组件（子组件不进入全局 WidgetRegistry），
//! 以此保证"先画内容、后画徽标"的 z-order（registry 为 HashMap 迭代，顺序不可靠）。
//! 子组件的鼠标交互（Button 按下/hover/释放、Label hover）通过 Badge 的
//! handle_content_* 方法转发，事件以子组件自身 id 派发。

use std::cell::RefCell;

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

use crate::component::widget::widget_trait::{Clickable, ClickCallback, Widget, WidgetPtr};

/// 徽标控件结构体
/// 包裹内容并在右上角显示标记，支持数字溢出（max+）、小圆点（is-dot）等模式
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Badge {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 徽标显示内容（字符串或数字文本）
    pub value: String,
    /// 最大值，value 为数字且超过该值时显示 "{max}+"（Element 默认 99）
    pub max: Option<i64>,
    /// 是否以小圆点形式显示徽标
    pub is_dot: bool,
    /// 是否隐藏徽标（内容仍正常显示）
    pub hidden: bool,
    /// 主题类型：primary / success / warning / info / danger（默认 danger 红色）
    #[bind("type")]
    pub badge_type: String,
    /// value 为 "0" 时是否显示徽标（Element 默认 true）
    pub show_zero: bool,
    /// 自定义徽标背景色（覆盖 type 主题色）
    pub color: Option<Color>,
    /// 徽标文字字号
    pub font_size: f32,
    /// 背景色（用于增量重绘时清除自身区域残影，可选）
    pub background_color: Option<ColorStyle>,
    /// 包裹的子组件（id 为子组件的 component.id，事件转发时作为事件 widget_id）
    content_widgets: RefCell<Vec<(u64, WidgetPtr)>>,
    /// 点击回调（满足 Clickable trait 接口，徽标本身不直接响应点击）
    click_callback: Option<ClickCallback>,
}

impl Badge {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            value: String::new(),
            max: Some(99),
            is_dot: false,
            hidden: false,
            badge_type: String::new(),
            show_zero: true,
            color: None,
            font_size: 12.0,
            background_color: None,
            content_widgets: RefCell::new(Vec::new()),
            click_callback: None,
        }
    }

    /// 设置包裹的子组件列表（由工厂在创建 Badge 时注入）
    pub fn set_children(&mut self, children: Vec<(u64, WidgetPtr)>) {
        *self.content_widgets.borrow_mut() = children;
    }

    /// 包裹的子组件数量（日志用）
    pub fn content_count(&self) -> usize {
        self.content_widgets.borrow().len()
    }

    /// 沿祖先链为 Badge 内部**无显式底色**的子 Label 注入继承底色（构建期调用）。
    ///
    /// Badge 的内容子件由工厂内部创建、不进全局 registry，故主树注入够不到它们；
    /// 这里按 `bg_map[component.id]` 命中后下转 Label 并写入 `inherited_bg`。
    /// 该 `bg_map` 由 `compute_inherited_bg_map` 沿完整组件树（含 Badge 后代）算出，
    /// 因而子 Label 能正确继承 Badge 所在容器的底色，而非恒铺主题 surface（浅色＝白框）。
    pub fn inject_inherited_bg(&mut self, bg_map: &std::collections::HashMap<u64, crate::component::widget::label::BgSource>) {
        use crate::component::widget::label::Label;
        for (id, widget) in self.content_widgets.borrow().iter() {
            if let Some(&bgs) = bg_map.get(id) {
                if let Ok(mut w) = widget.lock() {
                    if let Some(label) = w.as_any_mut().downcast_mut::<Label>() {
                        if label.background_color.is_none() {
                            label.set_inherited_bg(Some(bgs));
                        }
                    }
                }
            }
        }
    }

    /// 按 component.id 查找内部子组件并设置属性（供 {{}} 绑定推送），命中返回 true
    pub fn set_child_attr(&mut self, child_id: u64, attr_name: &str, value: &str) -> bool {
        for (id, widget) in self.content_widgets.borrow().iter() {
            if *id == child_id {
                if let Ok(mut w) = widget.lock() {
                    w.set_attr(attr_name, value);
                    return true;
                }
            }
        }
        false
    }

    /// 主题类型对应的徽标背景色（Element 色板）
    fn theme_color(&self) -> Color {
        if let Some(c) = self.color {
            return c;
        }
        match self.badge_type.as_str() {
            "primary" => Color::rgb(64, 158, 255),   // #409EFF
            "success" => Color::rgb(103, 194, 58),   // #67C23A
            "warning" => Color::rgb(230, 162, 60),   // #E6A23C
            "info" => Color::rgb(144, 147, 153),     // #909399
            _ => Color::rgb(245, 108, 108),          // danger #F56C6C（默认）
        }
    }

    /// 是否需要显示徽标标记
    fn is_mark_visible(&self) -> bool {
        if self.hidden {
            return false;
        }
        if self.is_dot {
            return true;
        }
        if self.value.is_empty() {
            return false;
        }
        // show-zero 为 false 且 value 是数字 0 时隐藏
        if !self.show_zero {
            if let Ok(v) = self.value.trim().parse::<f64>() {
                if v == 0.0 {
                    return false;
                }
            }
        }
        true
    }

    /// 徽标最终显示文本（处理 max 溢出：数字超过 max 显示 "{max}+"）
    fn display_text(&self) -> String {
        if let Some(max) = self.max {
            if let Ok(v) = self.value.trim().parse::<i64>() {
                if v > max {
                    return format!("{}+", max);
                }
            }
        }
        self.value.clone()
    }

    /// 计算标记（小圆点或数字胶囊）的包围盒
    fn mark_rect(&self, render: &dyn Render) -> (f32, f32, f32, f32) {
        // 标记中心对齐内容右上角（各溢出半个尺寸，Element 风格）
        let cx = self.x + self.width;
        let cy = self.y;
        if self.is_dot {
            let s = 8.0f32;
            (cx - s / 2.0, cy - s / 2.0, s, s)
        } else {
            let text = self.display_text();
            let tw = render.get_text_width(&text, self.font_size);
            let h = self.font_size + 6.0;
            let w = (tw + 12.0).max(h);
            (cx - w / 2.0, cy - h / 2.0, w, h)
        }
    }

    /// 标记相对组件矩形的溢出包围盒（供父容器局部重绘时扩展裁剪区）。
    /// 标记中心对齐组件右上角，会向上/向右溢出组件边界；若容器把重绘
    /// 裁剪在组件矩形内，增量重绘后标记顶部会被裁掉（表现为数字上半缺失）。
    /// 返回值为绝对坐标；无可见标记或未溢出时返回 None。
    pub fn overflow_rect(&self, render: &dyn Render) -> Option<(f32, f32, f32, f32)> {
        if !self.is_mark_visible() {
            return None;
        }
        let (mx, my, mw, mh) = self.mark_rect(render);
        let x1 = mx.min(self.x);
        let y1 = my.min(self.y);
        let x2 = (mx + mw).max(self.x + self.width);
        let y2 = (my + mh).max(self.y + self.height);
        if x1 < self.x || y1 < self.y || x2 > self.x + self.width || y2 > self.y + self.height {
            Some((x1, y1, x2 - x1, y2 - y1))
        } else {
            None
        }
    }

    pub fn render(&self, render: &mut dyn Render) {
        // 1. 可选背景填充整个"内容区 ∪ 标记区"，清除增量重绘残影
        if let Some(bg) = self.background_color.clone() {
            let (mx, my, mw, mh) = self.mark_rect(render);
            let fx = self.x.min(mx);
            let fy = self.y.min(my);
            let fw = (self.x + self.width).max(mx + mw) - fx;
            let fh = (self.y + self.height).max(my + mh) - fy;
            let bg_rect = Rectangle::new(fx as i32, fy as i32, fw as i32, fh as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_attr)));
        }

        // 2. 渲染包裹的子组件内容（子组件坐标已由布局引擎计算为绝对坐标）
        for (_, widget) in self.content_widgets.borrow().iter() {
            if let Ok(w) = widget.lock() {
                w.render(render);
            }
        }

        // 3. 在内容之上绘制徽标标记
        if !self.is_mark_visible() {
            return;
        }
        let (mx, my, mw, mh) = self.mark_rect(render);
        let mark_color = self.theme_color();
        let radius = Radius::new_with_same(Unit::Px((mh / 2.0) as i32));
        let mark_rect = Rectangle::new_with_radius(mx as i32, my as i32, mw as i32, mh as i32, radius);
        let mark_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(mark_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(mark_rect, mark_attr)));

        if !self.is_dot {
            let text = self.display_text();
            let tw = render.get_text_width(&text, self.font_size);
            let tx = mx + (mw - tw) / 2.0;
            let ty = my + (mh - self.font_size) / 2.0;
            let mark_text = Text::new(tx as i32, ty as i32, text)
                .with_font(Font::new(crate::theme::get_theme().font_family.clone(), self.font_size));
            let text_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))));
            render.draw_shape(Shape::Text(ShapeAttr(mark_text, text_attr)));
        }
    }

    // ===== 子组件事件转发 =====

    /// 转发点击到内部子组件：命中可点击的 Button 时置为按下态，返回该子组件 id
    pub fn handle_content_click(&mut self, mx: f32, my: f32) -> Option<u64> {
        for (id, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if btn.handle_press(mx, my) {
                        return Some(*id);
                    }
                }
            }
        }
        None
    }

    /// 转发鼠标移动到内部子组件（Button/Label hover），状态变化返回 true
    pub fn handle_content_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        let mut changed = false;
        for (_, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    let old = btn.is_hovered;
                    btn.handle_hover(mx, my);
                    if old != btn.is_hovered {
                        changed = true;
                    }
                } else if let Some(label) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>() {
                    let old = label.is_hovered;
                    let hit = mx >= label.x && mx <= label.x + label.width
                        && my >= label.y && my <= label.y + label.height;
                    if old != hit {
                        label.is_hovered = hit;
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    /// 转发鼠标释放：复位内部 Button 按下态，有复位动作返回 true
    pub fn handle_content_mouse_release(&mut self) -> bool {
        let mut changed = false;
        for (_, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if btn.is_pressed {
                        btn.handle_release();
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    /// 清除内部子组件的 hover/按下状态（overlay 拦截等场景），有变化返回 true
    pub fn clear_content_interaction(&mut self) -> bool {
        let mut changed = false;
        for (_, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if btn.is_hovered {
                        btn.is_hovered = false;
                        changed = true;
                    }
                }
                if let Some(label) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>() {
                    if label.is_hovered {
                        label.is_hovered = false;
                        changed = true;
                    }
                }
            }
        }
        changed
    }
}

impl Widget for Badge {
    /// M15·C0：按 id 取包裹子组件，供拖拽总线寻址 Badge 内容里声明了 `draggable`/`drop-target`
    /// 的组件（子件由工厂内部创建并注入、不进主注册表）。无滚动，折算量 `(0,0)`。
    fn dnd_inner_find(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        let children = self.content_widgets.borrow();
        if let Some((_, widget)) = children.iter().find(|(cid, _)| *cid == id) {
            return Some((widget.clone(), (0.0, 0.0)));
        }
        for (_, widget) in children.iter() {
            if let Ok(cw) = widget.lock() {
                if let Some(found) = cw.dnd_inner_find(id) {
                    return Some(found);
                }
            }
        }
        None
    }

    fn render(&self, render: &mut dyn Render) {
        Badge::render(self, render);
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // value/max/is-dot/hidden/show-zero/type 等可解析字段交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl Clickable for Badge {
    fn on_click(&mut self) {
        if let Some(callback) = &mut self.click_callback {
            callback();
        }
    }

    fn set_click_callback(&mut self, callback: ClickCallback) {
        self.click_callback = Some(callback);
    }
}
