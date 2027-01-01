//! 悬浮窗（FloatLayout）模块
//!
//! 一个经 Overlay 层浮于所有内容之上、由按钮/API 切换显隐的**非模态悬浮面板**：
//! 内部持有可交互的真实 DSL 子件（不进主 `WidgetRegistry`，仿 [`super::dialog`]），
//! 在 Overlay 的 `render_fn` 内逐个渲染子树，点击/字符/按键事件从 registry 下钻转发进面板，
//! 子件的 `@click/@change/@input` 经 `pending_events` 冒泡派发。与 Dialog 的差异：
//! - 无模态遮罩、无内置按钮、无标题栏：点面板外不关闭，显隐只由命令式 API/`visible` 绑定驱动；
//! - 拖拽改由面板空白处发起（Dialog 用标题栏）；
//! - 新增右下角 resize 手柄、拖近窗口边缘自动吸边、可收起为圆形悬浮球（点球复展）。

/// `emit_horizontal` 的参数包，避免长参数列表。
/// `emit_vertical` 的参数包，避免长参数列表。
pub struct EmitVerticalArgs<'a> {
    pub container: &'a Component,
    pub kids: &'a [Component],
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub space: f32,
    pub chain: &'a mut Vec<String>,
}

pub struct EmitHorizontalArgs<'a> {
    pub container: &'a Component,
    pub kids: &'a [Component],
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub space: f32,
    pub chain: &'a mut Vec<String>,
}

use crate::component::widget::layout_util;
use crate::component::widget::widget_trait::{
    Widget, Clickable, OverlayEntry, OverlayRenderFn, OverlayClickFn, WidgetPtr, render_child_in_alpha,
};
use crate::event::event::{Event, EventType};
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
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
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

/// 悬浮面板内容子组件条目（镜像 [`super::dialog::DialogChild`]）。
///
/// 子件由 FloatLayout 内部手动布局并持有（不进主 `WidgetRegistry`），在 Overlay 的
/// `render_fn` 内渲染、事件从 registry 下钻转发进 FloatLayout。
pub struct FloatChild {
    /// 子组件实例（可 Send，能捕获进 Overlay 闭包渲染）
    pub widget: WidgetPtr,
    /// 子组件的 component.id（事件源 id，供 callback_handlers / 数据绑定按 id 命中）
    pub id: u64,
    /// 模板上声明的 DSL `id:` 字符串（无则空串）。
    /// 内容子件不进主注册表，按 id 寻址只能靠宿主自持这份明细
    /// （见 [`Widget::inner_dsl_entries`]）；直接取模板属性而非 `Widget::dsl_id()`，
    /// 故任何 tag 写了 `id:` 即可命中。
    pub dsl_id: String,
    /// 相对面板原点的基准 X（拖拽/复位时按 `fl.x + base_x` 重算绝对坐标）
    pub base_x: f32,
    /// 相对面板原点的基准 Y
    pub base_y: f32,
    /// 宽（绝对像素）
    pub w: f32,
    /// 高（绝对像素）
    pub h: f32,
    /// 组件标签（Button/Input/CheckBox/... 供 downcast 分发）
    pub tag: String,
    /// `@click` 处理器名（内部 Button 点击时以事件 value 冒泡）
    pub click_handler: Option<String>,
}

/// 悬浮窗面板。
pub struct FloatLayout {
    /// DSL 字符串标识（`id: xxx`）
    pub id: String,
    /// 组件名（供 `find_float_layout_by_name` 按名定位与显隐）
    pub name: String,
    /// Overlay 源 id（事件打标签用）= FloatLayout 的 component.id
    pub float_id: u64,

    // 面板几何（屏幕坐标，FloatLayout 为顶层浮窗，无 ScrollView 内嵌偏移折算）
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// 是否显示（显隐由命令式 API / `visible` 绑定驱动）
    pub is_visible: bool,
    /// 最小宽 / 最小高（resize 下限）
    pub min_width: f32,
    pub min_height: f32,
    /// 最大宽 / 最大高（resize / 布局上限；`None` = 未声明，无上限）
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,

    // 外观
    pub background_color: Option<ColorStyle>,
    pub border_color: Option<String>,
    pub border_width: Option<f32>,
    pub border_radius: f32,

    /// 内容子组件（在 Overlay 内渲染、事件下钻转发）
    pub children: Vec<FloatChild>,
    /// 内容子件声明的拖拽能力位 `(component.id, draggable, drop_target)`（advice §86 第1项）。
    pub content_dnd_caps: Vec<(u64, bool, bool)>,
    /// 内容子树的继承底色映射（`component.id → BgSource`）。
    ///
    /// 口径与 [`super::dialog::Dialog::content_bg_map`] / [`super::drawer::Drawer::content_bg_map`]
    /// 共用同一个 `overlay_content_bg_map` 助手，三类宿主不分头实现。
    pub content_bg_map: std::collections::HashMap<u64, crate::component::widget::label::BgSource>,
    /// 内容区绝对矩形 (x, y, w, h)，用于命中与重排
    pub content_rect: (f32, f32, f32, f32),
    /// 当前聚焦的内容子组件（Input/TextArea 打字/按键转发目标）
    focused_child: Option<WidgetPtr>,
    /// 内容子组件冒泡的语义事件（@click/@change/@input，供 registry 取出后派发）
    pending_events: Vec<Event>,

    // 拖拽/缩放交互态
    /// 是否正在拖拽移动面板
    pub is_dragging: bool,
    /// 按下点相对面板原点的偏移（拖拽时保持指针与面板同速平移）
    drag_dx: f32,
    drag_dy: f32,
    /// 是否正在右下角缩放
    pub is_resizing: bool,

    // 收起（悬浮球）态
    /// 是否已收起为悬浮球
    pub collapsed: bool,
    /// 是否显示并启用右上角「收起」球（`collapsible: false` 隐藏并禁用；已收起态点球复展不受限）
    pub collapsible: bool,
    /// 是否显示并启用右下角缩放手柄（`resizable: false` 时隐藏并禁用，用于内联编辑条等小浮层）
    pub resizable: bool,
    /// 收起前保存的面板矩形（复展时还原）
    saved_x: f32,
    saved_y: f32,
    saved_w: f32,
    saved_h: f32,
}

// ---- 尺寸常量（可后续 DSL 化）----
/// 右下角 resize 手柄命中/绘制尺寸（像素）
const RESIZE_GRIP: f32 = 14.0;
/// 右上角「收起」按钮命中/绘制半径（像素）
const COLLAPSE_R: f32 = 10.0;
/// 收起态悬浮球直径（像素）
const BALL_SIZE: f32 = 56.0;
/// 吸边阈值：拖拽/缩放释放时，边缘距窗口边小于此值即贴齐（像素）
const SNAP_THRESHOLD: f32 = 24.0;

impl FloatLayout {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            float_id: 0,
            x, y, width, height,
            is_visible: false,
            min_width: 160.0,
            min_height: 120.0,
            max_width: None,
            max_height: None,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 8.0,
            children: Vec::new(),
            content_dnd_caps: Vec::new(),
            content_bg_map: std::collections::HashMap::new(),
            content_rect: (0.0, 0.0, 0.0, 0.0),
            focused_child: None,
            pending_events: Vec::new(),
            is_dragging: false,
            drag_dx: 0.0,
            drag_dy: 0.0,
            is_resizing: false,
            collapsed: false,
            collapsible: true,
            resizable: true,
            saved_x: 0.0,
            saved_y: 0.0,
            saved_w: 0.0,
            saved_h: 0.0,
        }
    }

    /// 当前是否可见（供 registry 判定 Overlay 注册）
    pub fn is_open(&self) -> bool {
        self.is_visible
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.position_children();
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
        self.is_dragging = false;
        self.is_resizing = false;
        self.clear_focus();
    }

    // ======================== 几何/命中辅助 ========================

    /// 面板整体矩形（收起态为球外接框）
    fn panel_rect(&self) -> (f32, f32, f32, f32) {
        (self.x, self.y, self.width, self.height)
    }

    /// 右下角 resize 手柄矩形
    fn resize_grip_rect(&self) -> (f32, f32, f32, f32) {
        (self.x + self.width - RESIZE_GRIP, self.y + self.height - RESIZE_GRIP, RESIZE_GRIP, RESIZE_GRIP)
    }

    /// 右上角「收起」按钮中心
    fn collapse_center(&self) -> (f32, f32) {
        (self.x + self.width - COLLAPSE_R - 6.0, self.y + COLLAPSE_R + 6.0)
    }

    fn in_rect(mx: f32, my: f32, r: (f32, f32, f32, f32)) -> bool {
        mx >= r.0 && mx <= r.0 + r.2 && my >= r.1 && my <= r.1 + r.3
    }

    // ======================== 事件：点击 ========================

    /// 处理鼠标点击。返回 `true` 表示点击落在面板内（供 registry 决定是否重注册 Overlay）。
    /// 非模态：点面板外不关闭（返回 false，事件穿透到底层）。
    /// `render` 供内容子组件（Input/TextArea）按点击位置测量文本宽度以定位光标。
    pub fn handle_mouse_click(&mut self, mx: f32, my: f32, render: &mut dyn Render) -> bool {
        if !self.is_visible {
            return false;
        }

        // 收起态：命中悬浮球 → 复展
        if self.collapsed {
            if Self::in_rect(mx, my, self.panel_rect()) {
                self.expand();
                return true;
            }
            return false;
        }

        // ① 右上角「收起」按钮（`collapsible: false` 时禁用，放行给面板拖拽移动）
        let (ccx, ccy) = self.collapse_center();
        let dxc = mx - ccx;
        let dyc = my - ccy;
        if self.collapsible && dxc * dxc + dyc * dyc <= (COLLAPSE_R + 2.0) * (COLLAPSE_R + 2.0) {
            self.collapse();
            return true;
        }

        // ② 右下角 resize 手柄（`resizable: false` 时禁用）
        if self.resizable && Self::in_rect(mx, my, self.resize_grip_rect()) {
            self.is_resizing = true;
            self.is_dragging = false;
            return true;
        }

        // ③ 命中内容子件：转发（子件交互不触发拖拽）
        if self.hit_content_child(mx, my, render) {
            return true;
        }

        // ④ 落在面板空白处 → 开始拖拽移动
        if Self::in_rect(mx, my, self.panel_rect()) {
            self.is_dragging = true;
            self.is_resizing = false;
            self.drag_dx = mx - self.x;
            self.drag_dy = my - self.y;
            return true;
        }

        // ⑤ 面板外 → 非模态忽略
        false
    }

    /// 命中并分发内容子组件点击（逐条镜像 [`super::dialog::Dialog::hit_content_child`]）。
    fn hit_content_child(&mut self, mx: f32, my: f32, render: &mut dyn Render) -> bool {
        use crate::operation::clickable::Clickable;
        let hit_idx = self.children.iter().position(|fc| {
            let cx = self.x + fc.base_x;
            let cy = self.y + fc.base_y;
            mx >= cx && mx <= cx + fc.w && my >= cy && my <= cy + fc.h
        });
        let idx = match hit_idx {
            Some(i) => i,
            None => return false,
        };
        let wp = self.children[idx].widget.clone();
        let handler = self.children[idx].click_handler.clone();
        let cid = self.children[idx].id;
        // 点击内容子件前先清除其它输入的聚焦态（同一时刻只有一个输入源）
        {
            if let Ok(w) = wp.lock() {
                let is_input = w.as_any()
                    .downcast_ref::<crate::component::widget::input::Input>().is_some()
                    || w.as_any()
                        .downcast_ref::<crate::component::widget::textarea::TextArea>().is_some();
                if is_input {
                    drop(w);
                    self.clear_focus_except(Some(&wp));
                }
            }
        }
        if let Ok(mut w) = wp.lock() {
            // Input：聚焦并按点击位置定位光标
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                && !input.is_disabled {
                    if let Some(dir) = input.step_button_dir(mx, my) {
                        let before = input.text.clone();
                        input.apply_step(dir);
                        if input.text != before {
                            let v = input.text.clone();
                            self.pending_events.push(Event::new(EventType::Input, cid).with_value(v.clone()));
                            self.pending_events.push(Event::new(EventType::Change, cid).with_value(v));
                        }
                    } else if input.is_clear_button_clicked(mx, my) {
                        input.clear_text();
                    } else if input.is_password_toggle_clicked(mx, my) {
                        input.toggle_password_visible();
                    } else {
                        input.set_focused(true);
                        input.set_cursor_from_click(mx, render);
                        input.start_drag_selection(render);
                        input.clear_selection();
                        self.focused_child = Some(wp.clone());
                    }
                    return true;
                }
            // TextArea：聚焦并开始拖拽选区（readonly 只读框同样可框选/复制）
            if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    textarea.set_focused(true);
                    textarea.start_drag_selection(mx, my, render);
                    self.focused_child = Some(wp.clone());
                    return true;
                }
            // Button：置按下态并以 @click handler 名冒泡（value=handler，走事件 value 兜底路由）
            if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                btn.is_pressed = true;
                if let Some(h) = handler {
                    self.pending_events.push(
                        Event::new(EventType::Click, cid)
                            .with_value(h)
                            .with_item_data(btn.label.clone()),
                    );
                }
                return true;
            }
            // CheckBox：切换勾选并冒泡 @change（value 用 bool，避免按下即被陈旧模型回推复位）
            if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                checkbox.toggle();
                self.pending_events.push(
                    Event::new(EventType::Change, cid).with_value(checkbox.checked),
                );
                return true;
            }
            // Switch：切换并冒泡 @change
            if let Some(switch) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                switch.toggle();
                self.pending_events.push(
                    Event::new(EventType::Change, cid).with_value(switch.checked),
                );
                return true;
            }
            // RadioGroup：点选并冒泡 @change
            if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                radio.handle_mouse_click(mx, my);
                self.pending_events.push(
                    Event::new(EventType::Change, cid).with_value(radio.get_selected_value().unwrap_or("")),
                );
                return true;
            }
            // Slider：按下定位并冒泡 @change
            if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                && slider.handle_mouse_click(mx, my) {
                    self.pending_events.push(
                        Event::new(EventType::Change, cid).with_value(slider.event_value()),
                    );
                    return true;
                }
            // 声明了 `@click` 的其余内容子件（含 HLayout / VLayout 容器与 Label / Image）：
            // 与 Dialog/Drawer 同口径派发 Click，value=handler；未声明者仍吞掉点击防止误拖拽。
            if let Some(h) = handler {
                self.pending_events.push(Event::new(EventType::Click, cid).with_value(h));
            }
            return true;
        }
        false
    }

    // ======================== 事件：鼠标移动（拖拽/缩放） ========================

    /// 处理鼠标移动：拖拽平移 / 右下角缩放。返回 `true` 表示面板几何发生变化
    /// （调用方据此重注册 Overlay 并让内容子件随面板平移）。
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_visible {
            return false;
        }
        if self.is_resizing {
            let mut nw = (mx - self.x).max(self.min_width).max(BALL_SIZE);
            let mut nh = (my - self.y).max(self.min_height).max(BALL_SIZE);
            // 上限约束：与主布局引擎同口径——非法组合（min > max）按 max 优先。
            if let Some(mw) = self.max_width {
                nw = nw.min(mw.max(BALL_SIZE));
            }
            if let Some(mh) = self.max_height {
                nh = nh.min(mh.max(BALL_SIZE));
            }
            let changed = (nw - self.width).abs() > 0.5 || (nh - self.height).abs() > 0.5;
            if changed {
                self.width = nw;
                self.height = nh;
                self.relayout_children();
            }
            return changed;
        }
        if self.is_dragging {
            let nx = mx - self.drag_dx;
            let ny = my - self.drag_dy;
            let changed = (nx - self.x).abs() > 0.5 || (ny - self.y).abs() > 0.5;
            if changed {
                self.x = nx;
                self.y = ny;
                self.position_children();
            }
            return changed;
        }
        false
    }

    // ======================== 事件：鼠标释放（吸边 + 复位按下态） ========================

    /// 处理鼠标释放：结束拖拽/缩放并做**吸边**（边缘距窗口边 < SNAP_THRESHOLD 则贴齐）；
    /// 复位内容子件按下/选区拖拽态（镜像 [`super::dialog::Dialog::handle_mouse_release`]）。
    pub fn handle_mouse_release(&mut self, win_w: f32, win_h: f32) {
        self.is_dragging = false;
        self.is_resizing = false;
        self.snap_to_edge(win_w, win_h);
        for fc in &self.children {
            if let Ok(mut w) = fc.widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    btn.is_pressed = false;
                }
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_dragging {
                        input.end_drag_selection();
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_dragging {
                        textarea.end_drag_selection();
                    }
            }
        }
    }

    /// 吸边：将贴近日内的窗口边贴齐（左/右/上/下各取最近的一条），保持面板/球在窗口内。
    fn snap_to_edge(&mut self, win_w: f32, win_h: f32) {
        if win_w <= 0.0 || win_h <= 0.0 {
            return;
        }
        let left_gap = self.x;
        let right_gap = win_w - (self.x + self.width);
        let top_gap = self.y;
        let bottom_gap = win_h - (self.y + self.height);
        // 水平方向：左右谁更近且阈值内
        if left_gap <= right_gap && left_gap < SNAP_THRESHOLD {
            self.x = 0.0;
        } else if right_gap < SNAP_THRESHOLD {
            self.x = win_w - self.width;
        }
        // 垂直方向：上/下谁更近且阈值内
        if top_gap <= bottom_gap && top_gap < SNAP_THRESHOLD {
            self.y = 0.0;
        } else if bottom_gap < SNAP_THRESHOLD {
            self.y = win_h - self.height;
        }
        self.position_children();
    }

    // ======================== 收起 / 复展（悬浮球） ========================

    /// 收起为悬浮球：保存当前矩形，缩成小球停靠在原面板中心，并把球吸到最近的左右边。
    fn collapse(&mut self) {
        self.saved_x = self.x;
        self.saved_y = self.y;
        self.saved_w = self.width;
        self.saved_h = self.height;
        // 球心 = 原面板中心
        let cx = self.x + self.width / 2.0;
        let cy = self.y + self.height / 2.0;
        self.width = BALL_SIZE;
        self.height = BALL_SIZE;
        self.x = cx - BALL_SIZE / 2.0;
        self.y = cy - BALL_SIZE / 2.0;
        self.collapsed = true;
        self.clear_focus();
    }

    /// 复展：还原收起前面板矩形与内容子件坐标。
    fn expand(&mut self) {
        self.x = self.saved_x;
        self.y = self.saved_y;
        self.width = self.saved_w;
        self.height = self.saved_h;
        self.collapsed = false;
        self.position_children();
    }

    // ======================== Overlay ========================

    /// 创建 Overlay 条目（show / 拖拽 / 缩放 / 收起 状态变化后调用）。
    pub fn create_overlay_entry(&self, source_id: u64, _window_width: f32, _window_height: f32) -> OverlayEntry {
        let (x, y, width, height) = (self.x, self.y, self.width, self.height);
        let collapsed = self.collapsed;
        let collapsible = self.collapsible;
        let resizable = self.resizable;
        let bg_opt = self.background_color.clone();
        let border_opt = self.border_color.clone();
        let bw_opt = self.border_width;
        let radius = self.border_radius;
        // 内容子组件：克隆其 WidgetPtr（Arc 廉价克隆），在 Overlay 内按绝对坐标自绘。
        // 连 id 一起捕获——内层子件各自的 `opacity` 要独立生效（见 `render_child_in_alpha`）。
        let children: Vec<(u64, WidgetPtr)> = self.children.iter().map(|fc| (fc.id, fc.widget.clone())).collect();

        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let theme = crate::theme::get_theme();

            if collapsed {
                // 悬浮球：圆形底 + 居中展开字形「▣」
                let ccx = x + width / 2.0;
                let ccy = y + height / 2.0;
                let circle = Circle::new(ccx, ccy, width / 2.0);
                let attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color)));
                render.draw_shape(Shape::Circle(ShapeAttr(circle, attr)));
                let glyph = "▣";
                let fs = 20.0;
                let gw = render.get_text_width(glyph, fs);
                let t = Text::new((ccx - gw / 2.0) as i32, (ccy - fs / 2.0) as i32, glyph.to_string())
                    .with_font(Font::new(theme.font_family.clone(), fs));
                let tattr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))));
                render.draw_shape(Shape::Text(ShapeAttr(t, tattr)));
                return;
            }

            // 面板主体（圆角矩形背景）
            let bg_style = bg_opt.clone().unwrap_or(ColorStyle::Color(theme.dialog_bg_color));
            let panel = Rectangle::new_with_radius(
                x as i32,
                y as i32,
                width as i32,
                height as i32,
                Radius::new_with_same(Unit::Px(radius as i32)),
            );
            render.draw_shape(Shape::Rectangle(ShapeAttr(panel,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style)))));

            // 边框（纯色 4 矩形近似；渐变解析同 Dialog，此处取纯色分支）
            let border_style = border_opt.as_ref()
                .map(|s| crate::ui::gradient_util::resolve_paint(Some(s), theme.border_color))
                .unwrap_or(ColorStyle::Color(theme.border_color));
            let bw = bw_opt.unwrap_or(1.0).max(1.0);
            if let ColorStyle::Color(bc) = border_style {
                let top = Rectangle::new(x as i32, y as i32, width as i32, bw as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(top, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                let bottom = Rectangle::new(x as i32, (y + height - bw) as i32, width as i32, bw as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                let left = Rectangle::new(x as i32, y as i32, bw as i32, height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(left, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                let right = Rectangle::new((x + width - bw) as i32, y as i32, bw as i32, height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(right, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
            }

            // 内容子组件：按绝对坐标在 Overlay 内自绘（子件已含自身 x/y，无需再偏移）。
            for (cid, child) in &children {
                if let Ok(w) = child.lock() {
                    render_child_in_alpha(&**w, render, *cid);
                }
            }

            // 右下角 resize 手柄（两条短斜线示意；`resizable: false` 时隐藏）
            if resizable {
                let hx = x + width - RESIZE_GRIP;
                let hy = y + height - RESIZE_GRIP;
                let grip_color = ColorStyle::Color(theme.on_surface_color);
                for k in 0..3 {
                    let off = (k as f32) * 4.0;
                    let l1 = Rectangle::new(
                        (hx + 6.0 + off) as i32,
                        (hy + RESIZE_GRIP - 3.0) as i32,
                        (RESIZE_GRIP - off - 6.0).max(2.0) as i32,
                        2,
                    );
                    render.draw_shape(Shape::Rectangle(ShapeAttr(l1,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(grip_color.clone())))));
                }
            }

                // 右上角「收起」小圆钮 + 几何向下箭头（`collapsible: false` 时整块不绘）
                if collapsible {
                    let (ccx, ccy) = (x + width - COLLAPSE_R - 6.0, y + COLLAPSE_R + 6.0);
                    let btn = Circle::new(ccx, ccy, COLLAPSE_R);
                    render.draw_shape(Shape::Circle(ShapeAttr(btn,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(0, 0, 0, 40)))))));
                    crate::common::icon_draw::draw_chevron(crate::common::icon_draw::DrawChevronArgs { render, cx: ccx, cy: ccy, half_w: 4.0, half_h: 2.5, w: 1.6, color: theme.on_surface_color, dir: b'd' });
                }
        });

        // 点击命中：收起态判球外接框，否则判面板矩形
        let click_fn: OverlayClickFn = Box::new(move |mx: f32, my: f32| -> bool {
            mx >= x && mx <= x + width && my >= y && my <= y + height
        });

        OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds: (x, y, width, height),
        }
    }

    // ======================== 自定义内容子组件构建 ========================

    /// 由 DSL 子节点构建内容子组件（镜像 [`super::dialog::Dialog::build_content_children`]）。
    /// FloatLayout 是浮层组件，其子节点不参与主布局引擎，故内容布局在此手动完成：
    /// 单子为容器（VLayout/HLayout/Box）→ 直接铺满内容区；多子 → 隐式竖排。
    ///
    /// 参数同样改为**宿主节点**：隐式竖排的容器级 `gravity`/`justify-content` 只写在宿主身上
    pub fn build_content_children(&mut self, host: &Component, cx: f32, cy: f32, cw: f32, ch: f32) {
        let children = &host.children;
        self.content_rect = (cx, cy, cw, ch);
        self.children.clear();
        self.content_dnd_caps.clear();
        // 同 Dialog / Drawer —— 重建时必须重算一次继承底色，
        // 且要放在 `is_empty` 早退之前，重建后旧 id 随之失效。
        self.content_bg_map =
            crate::component::widget::widget_trait::overlay_content_bg_map(host);
        if children.is_empty() {
            return;
        }
        if children.len() == 1 && Self::is_layout_container(&children[0].tag) {
            self.emit_subtree(&children[0], cx, cy, cw, ch, &mut Vec::new());
        } else {
            // 隐式竖排：space 默认 8，容器级声明取宿主节点
            self.emit_vertical(EmitVerticalArgs { container: host, kids: children, x: cx, y: cy, w: cw, h: ch, space: 8.0, chain: &mut Vec::new() });
        }
        // P1-5 容器级缩放：FloatLayout 子件不进主布局引擎，缩放在此按内容区左上角为基准
        // 施加到已排定的子件几何上（与主布局 `locate::scale_result_about` 同口径）。
        let s = huiyu_gui_ui::tree::locate::component_scale(host);
        if (s - 1.0).abs() > 1e-4 {
            let (ox, oy) = (cx, cy);
            for fc in &mut self.children {
                let abs_x = self.x + fc.base_x;
                let abs_y = self.y + fc.base_y;
                let nx = ox + (abs_x - ox) * s;
                let ny = oy + (abs_y - oy) * s;
                fc.base_x = nx - self.x;
                fc.base_y = ny - self.y;
                fc.w *= s;
                fc.h *= s;
                if let Ok(mut w) = fc.widget.lock() {
                    w.set_size(fc.w, fc.h);
                }
            }
        }
        self.position_children();
    }

    /// 递归展开一棵子树：容器 → 布局其子；叶子 → create_widget 并登记 FloatChild。
    fn emit_subtree(&mut self, c: &Component, x: f32, y: f32, w: f32, h: f32, _chain: &mut Vec<String>) {
        // hidden 子树：不创建/不递归（级联）。宿主 emit_* 放置循环已另行跳过其 offset 以保证不占位。
        if huiyu_gui_ui::tree::locate::is_hidden_component(c) {
            return;
        }
        let tag = c.tag.as_str();
        if tag == "VLayout" || tag == "Box" || tag == "BoxLayout" {
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            // 四边内边距与主布局引擎同源（此前只认 `padding` 简写，页面上写的
            // `padding-left/top/right/bottom` 在浮动面板内容里静默失效）。
            let (pl, pt, pr, pb) = layout_util::padding(c);
            self.emit_vertical(EmitVerticalArgs { container: c, kids: &c.children, x: x + pl, y: y + pt, w: (w - pl - pr).max(0.0), h: (h - pt - pb).max(0.0), space, chain: _chain });
        } else if tag == "HLayout" {
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            let (pl, pt, pr, pb) = layout_util::padding(c);
            self.emit_horizontal(EmitHorizontalArgs { container: c, kids: &c.children, x: x + pl, y: y + pt, w: (w - pl - pr).max(0.0), h: (h - pt - pb).max(0.0), space, chain: _chain });
        } else if layout_util::is_stack_family(tag) {
            // 同族扩散面：叠放族此前在本白名单里没有分支 ⇒ 掉到叶子分支，
            // 只 `create_and_push` 出容器自身（背景/边框照画）、页子件一个都不建。
            // 容器自身的尺寸解析必须沿用下面叶子那套（改造前就走叶子），否则会丢掉声明宽高；
            // 子件再按主引擎 `locate::calculate_box_layout` 的同一套叠放几何递归落位。
            let box_w = if Self::is_match_parent(c, "width") { w } else { layout_util::size_or(c, "width", w) };
            let box_h = if Self::is_match_parent(c, "height") { h } else { layout_util::size_or(c, "height", h) };
            let (box_w, box_h) = layout_util::clamp_size(c, box_w, box_h, w, h);
            self.create_and_push(c, x, y, box_w, box_h);
            let kids = layout_util::stack_child_positions(c, x, y, box_w, box_h,
                |kid, _cw| layout_util::size_or(kid, "height", box_h));
            for (cx, cy, cw, ch, kid) in kids {
                self.emit_subtree(kid, cx, cy, cw, ch, _chain);
            }
        } else {
            let leaf_w = if Self::is_match_parent(c, "width") { w } else { layout_util::size_or(c, "width", w) };
            let leaf_h = if Self::is_match_parent(c, "height") { h } else { layout_util::size_or(c, "height", h) };
            let (leaf_w, leaf_h) = layout_util::clamp_size(c, leaf_w, leaf_h, w, h);
            self.create_and_push(c, x, y, leaf_w, leaf_h);
        }
    }

    /// 竖排布局（VLayout 语义）：space + fixed height / weight / match_parent
    ///
    /// 主轴（垂直）消费 `justify-content`、交叉轴（水平）消费 `gravity`/`h-align`，
    /// 取值与算式走主引擎同一出口，缺省档（未声明 ⇒ `(0, 0)`、贴左）逐字等于改造前行为。
    fn emit_vertical(&mut self, args: EmitVerticalArgs<'_>) {
    let EmitVerticalArgs { container, kids, x, y, w, h, space, chain } = args;
        // hidden 子件不占位、也不占 gap：先过滤再统计，否则 gap 总数会偏大。
        let visible = layout_util::visible_slice(kids);
        let n = visible.len();
        let mut total_weight = 0.0f32;
        let mut fixed_height = 0.0f32;
        for kid in &visible {
            if Self::is_match_parent(kid, "height") {
            } else if let Some(wt) = Self::attr_weight(kid, "weight") {
                total_weight += wt;
            } else {
                fixed_height += layout_util::size_or(kid, "height", 0.0);
            }
        }
        let weight_available = (h - fixed_height - layout_util::gap_total(space, n)).max(0.0);
        // 主轴余量口径：有 match_parent 高度子件时剩余已被它吃掉、有 weight 子件时由
        // `justify` 的互斥开关挡下，都不再二次分布（同主引擎 G1 那条边界）。
        let mp_height_present = visible.iter().any(|k| Self::is_match_parent(k, "height"));
        let main_slack = if mp_height_present { 0.0 } else { weight_available };
        let (lead, extra_gap) = layout_util::justify(container, main_slack, n, total_weight > 0.0);
        let mut child_y = y + lead;
        for (placed, kid) in visible.iter().enumerate() {
            let child_h = if Self::is_match_parent(kid, "height") {
                h
            } else if let Some(wt) = Self::attr_weight(kid, "weight") {
                if total_weight > 0.0 { weight_available * wt / total_weight } else { 0.0 }
            } else {
                layout_util::size_or(kid, "height", if n == 1 { h } else { 32.0 })
            };
            let child_w = if Self::is_match_parent(kid, "width") { w } else { layout_util::size_or(kid, "width", w) };
            let (child_w, child_h) = layout_util::clamp_size(kid, child_w, child_h, w, h);
            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）；
            // `justify-content` 追加的余量与 space 同处累加，第 k 件即 lead + gap×k。
            if placed > 0 {
                child_y += space + extra_gap;
            }
            let child_x = x + layout_util::h_shift(kid, container, "left", w, child_w);
            self.emit_subtree(kid, child_x, child_y, child_w, child_h, chain);
            child_y += child_h;
        }
    }

    /// 横排布局（HLayout 语义）：space + weight / match_parent 分宽
    ///
    /// 主轴（水平）消费 `justify-content`、交叉轴（垂直）消费 `gravity`/`v-align`，
    /// 口径与 [`Self::emit_vertical`] 对称；未声明时 `(0, 0)` + 贴行顶，逐像素不变。
    fn emit_horizontal(&mut self, args: EmitHorizontalArgs<'_>) {
    let EmitHorizontalArgs { container, kids, x, y, w, h, space, chain } = args;
        // hidden 子件不占位、也不占 gap。
        let visible = layout_util::visible_slice(kids);
        let n = visible.len();
        let mut fixed_width = 0.0f32;
        let mut total_weight = 0.0f32;
        let mut match_count = 0usize;
        for kid in &visible {
            if Self::is_match_parent(kid, "width") {
                match_count += 1;
            } else if let Some(wt) = Self::attr_weight(kid, "weight") {
                total_weight += wt;
            } else {
                fixed_width += layout_util::size_or(kid, "width", 80.0);
            }
        }
        let remaining = (w - fixed_width - layout_util::gap_total(space, n)).max(0.0);
        let mp_width_present = visible.iter().any(|k| Self::is_match_parent(k, "width"));
        let main_slack = if mp_width_present { 0.0 } else { remaining };
        let (lead, extra_gap) = layout_util::justify(container, main_slack, n, total_weight > 0.0);
        let mut child_x = x + lead;
        for (placed, kid) in visible.iter().enumerate() {
            let child_w = if Self::is_match_parent(kid, "width") {
                if match_count > 0 { remaining / match_count as f32 } else { 0.0 }
            } else if let Some(wt) = Self::attr_weight(kid, "weight") {
                if total_weight > 0.0 { remaining * wt / total_weight } else { 0.0 }
            } else {
                layout_util::size_or(kid, "width", 80.0)
            };
            let child_h = if Self::is_match_parent(kid, "height") { h } else { layout_util::size_or(kid, "height", h) };
            let (child_w, child_h) = layout_util::clamp_size(kid, child_w, child_h, w, h);
            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）。
            if placed > 0 {
                child_x += space + extra_gap;
            }
            let child_y = y + layout_util::v_shift(kid, container, "top", h, child_h);
            self.emit_subtree(kid, child_x, child_y, child_w, child_h, chain);
            child_x += child_w;
        }
    }

    fn create_and_push(&mut self, c: &Component, x: f32, y: f32, w: f32, h: f32) {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;
        let layout = LayoutResult {
            id: c.id,
            name: c.tag.clone(),
            x, y, width: w, height: h,
            children: Vec::new(),
        };
        if let Some(widget) = create_widget(c, &layout, 1.0) {
            // 建件后按 id 查表注入继承底色，与主递归 / ScrollView / Tab 同构。
            crate::component::widget::widget_trait::apply_inherited_bg(&widget, c, &self.content_bg_map);
            let click_handler = match c.attributes.get("@click") {
                Some(AttrValue::String(s)) => Some(s.clone()),
                _ => None,
            };
            // §86 第1项：登记内容子件的 DnD 能力位（见 Widget::host_dnd_child_caps）。
            let truthy = |k: &str| match c.attributes.get(k) {
                Some(AttrValue::Bool(b)) => *b,
                Some(AttrValue::String(s)) => matches!(s.as_str(), "true" | "1" | "on"),
                _ => false,
            };
            let dr = truthy("draggable");
            let dt = truthy("drop-target");
            if dr || dt {
                self.content_dnd_caps.push((c.id, dr, dt));
            }
            self.children.push(FloatChild {
                widget,
                id: c.id,
                dsl_id: crate::component::widget::widget_trait::component_dsl_id(c).unwrap_or_default(),
                base_x: x - self.x,
                base_y: y - self.y,
                w, h,
                tag: c.tag.clone(),
                click_handler,
            });
        }
    }

    /// resize 后按内容区重新布局子件（保留子件基坐标不变：仅面板平移时随动，
    /// 缩放时子件锚定左上角，故无需重算；此方法为未来自适应铺满预留入口）。
    fn relayout_children(&mut self) {
        // 当前设计：子件基坐标固定，缩放不重排；仅确保坐标与面板原点一致。
        self.position_children();
    }

    /// 把内容子组件按当前面板原点重排到绝对坐标。
    pub fn position_children(&mut self) {
        let ox = self.x;
        let oy = self.y;
        for fc in &mut self.children {
            let ax = ox + fc.base_x;
            let ay = oy + fc.base_y;
            if let Ok(mut w) = fc.widget.lock() {
                w.set_position(ax, ay);
            }
        }
    }

    /// 取出并清空内容子组件冒泡的语义事件。
    pub fn take_pending_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.pending_events)
    }

    /// 通过 component id 在内容子组件中查找 widget（供数据绑定/属性下钻）。
    pub fn find_widget_by_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        self.children.iter().find(|fc| fc.id == widget_id).map(|fc| fc.widget.clone())
    }

    /// 返回所有内容子组件的 (id, widget) 列表（供 registry 重建时收集数据绑定）。
    pub fn inner_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
        self.children.iter().map(|fc| (fc.id, fc.widget.clone())).collect()
    }

    /// 下钻设置内容子组件属性（{{}} 绑定推送到内部组件时经 registry 兜底调用）。
    pub fn set_inner_widget_attr(&mut self, widget_id: u64, attr_name: &str, value: &str) -> bool {
        if let Some(fc) = self.children.iter_mut().find(|fc| fc.id == widget_id) {
            if let Ok(mut w) = fc.widget.lock() {
                crate::component::widget::widget_trait::set_widget_attr_with_common(&mut **w, attr_name, value);
            }
            return true;
        }
        false
    }

    fn clear_focus(&mut self) {
        self.clear_focus_except(None);
    }

    fn clear_focus_except(&mut self, keep: Option<&WidgetPtr>) {
        for fc in &self.children {
            if let Some(k) = keep
                && std::sync::Arc::ptr_eq(k, &fc.widget) {
                    continue;
                }
            if let Ok(mut w) = fc.widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && input.is_number {
                        let before = input.text.clone();
                        input.normalize_number();
                        if input.text != before && fc.id != 0 {
                            let v = input.text.clone();
                            self.pending_events.push(Event::new(EventType::Change, fc.id).with_value(v));
                        }
                    }
                    input.set_focused(false);
                }
                if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    ta.set_focused(false);
                }
            }
        }
        if keep.is_none() {
            self.focused_child = None;
        }
    }

    /// 点击浮层外部时清除内容输入焦点，并上抛 `@blur`（内容变化时补发 `@change`）。
    ///
    /// 浮层子件不进主 `WidgetRegistry`，基础层的清焦点链触及不到；双击内联编辑条
    /// 正是借此在「点击其他地方」时收到 `@blur` 并保存。
    /// `press_pos` 为本次按下坐标：落在内容子件矩形内说明点是浮层自身，保持焦点不动，
    /// 避免编辑条内点击先失焦提交、再重新聚焦。返回是否发生焦点/悬停跃变（供标脏）。
    pub fn blur_input_focus_on_outside_press(
        &mut self,
        events: &mut Vec<Event>,
        press_pos: Option<(f32, f32)>,
    ) -> bool {
        if !self.is_visible || self.collapsed {
            return false;
        }
        if let Some((x, y)) = press_pos
            && self.host_content_hit(x, y)
        {
            return false;
        }
        let mut state_changed = false;
        for fc in &self.children {
            if let Ok(mut w) = fc.widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    let interacted = input.is_focused || input.is_hovered;
                    if input.is_focused {
                        input.finalize_ime_preedit(true);
                        if input.is_number {
                            input.normalize_number();
                        }
                        let text_changed = input.text != input.text_on_focus;
                        let cur = input.text.clone();
                        input.set_focused(false);
                        // Blur 携带当前文本，业务据此提交，不依赖 @input 回调的入队顺序
                        events.push(Event::new(EventType::Blur, fc.id).with_value(cur.clone()));
                        if text_changed {
                            events.push(Event::new(EventType::Change, fc.id).with_value(cur));
                        }
                    }
                    if input.is_hovered {
                        input.is_hovered = false;
                    }
                    state_changed |= interacted;
                } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    let interacted = ta.is_focused || ta.is_hovered;
                    if ta.is_focused {
                        ta.finalize_ime_preedit(true);
                        let text_changed = ta.text != ta.text_on_focus;
                        let cur = ta.text.clone();
                        ta.set_focused(false);
                        events.push(Event::new(EventType::Blur, fc.id).with_value(cur.clone()));
                        if text_changed {
                            events.push(Event::new(EventType::Change, fc.id).with_value(cur));
                        }
                    }
                    if ta.is_hovered {
                        ta.is_hovered = false;
                    }
                    state_changed |= interacted;
                }
            }
        }
        if self.focused_child.take().is_some() {
            state_changed = true;
        }
        state_changed
    }

    /// 转发字符输入到聚焦的内容子组件（Input/TextArea）。返回是否命中。
    pub fn handle_char_input(&mut self, c: char) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        let cid = self.children.iter().find(|fc| std::sync::Arc::ptr_eq(&fc.widget, &wp)).map(|fc| fc.id).unwrap_or(0);
        if let Ok(mut w) = wp.lock() {
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused && !input.is_readonly && !input.is_disabled {
                    input.insert_char(c);
                    if cid != 0 {
                        self.pending_events.push(
                            Event::new(EventType::Input, cid).with_value(input.text.clone()),
                        );
                    }
                    return true;
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused && !ta.is_readonly {
                    if c == '\n' || c == '\r' {
                        ta.insert_newline();
                    } else {
                        ta.insert_char(c);
                    }
                    if cid != 0 {
                        self.pending_events.push(
                            Event::new(EventType::Input, cid).with_value(ta.text.clone()),
                        );
                    }
                    return true;
                }
        }
        false
    }

    /// 转发按键事件到聚焦的内容子组件。返回是否命中。
    pub fn handle_key_event(&mut self, key: &str, mods: crate::event::KeyMods) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        let cid = self.children.iter().find(|fc| std::sync::Arc::ptr_eq(&fc.widget, &wp)).map(|fc| fc.id).unwrap_or(0);
        if let Ok(mut w) = wp.lock() {
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused && !input.is_readonly && !input.is_disabled {
                    if key == "Enter" {
                        if cid != 0 {
                            self.pending_events.push(
                                Event::new(EventType::Confirm, cid).with_value(input.text.clone()),
                            );
                        }
                        return true;
                    }
                    // 其余按键（含 Ctrl+A/C/X/V 全选/复制/剪切/粘贴）统一交由组件处理；
                    // 仅在会改变文本的按键上冒泡 @input（与 handle_char_input 一致）。
                    if input.handle_key(key) {
                        if matches!(key, "Backspace" | "Delete" | "Ctrl+x" | "Ctrl+v") && cid != 0 {
                            self.pending_events.push(
                                Event::new(EventType::Input, cid).with_value(input.text.clone()),
                            );
                        }
                        return true;
                    }
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused {
                    return ta.handle_key(key, mods);
                }
        }
        false
    }

    /// 转发 IME 预编辑到聚焦的内容子组件。返回是否命中。
    pub fn handle_ime_preedit(&mut self, text: &str) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        if let Ok(mut w) = wp.lock() {
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused {
                    input.set_ime_preedit(Some(text.to_string()));
                    return true;
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused {
                    ta.set_ime_preedit(Some(text.to_string()));
                    return true;
                }
        }
        false
    }

    /// 转发 IME 提交到聚焦的内容子组件。返回是否命中。
    pub fn handle_ime_commit(&mut self, text: &str) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        let cid = self.children.iter().find(|fc| std::sync::Arc::ptr_eq(&fc.widget, &wp)).map(|fc| fc.id).unwrap_or(0);
        if let Ok(mut w) = wp.lock() {
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused && !input.is_readonly && !input.is_disabled {
                    input.commit_ime_text(text);
                    if cid != 0 {
                        self.pending_events.push(
                            Event::new(EventType::Input, cid).with_value(input.text.clone()),
                        );
                    }
                    return true;
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused && !ta.is_readonly {
                    ta.commit_ime_text(text);
                    if cid != 0 {
                        self.pending_events.push(
                            Event::new(EventType::Input, cid).with_value(ta.text.clone()),
                        );
                    }
                    return true;
                }
        }
        false
    }

    /// 当前聚焦的内容子组件是否为文本输入。
    /// 已聚焦内容子件的 component.id（供 WidgetRegistry 把焦点指针指向宿主内层子件）。
    pub fn focused_inner_id(&self) -> Option<u64> {
        self.children.iter().find(|fc| {
            fc.widget.lock().map(|w| crate::component::widget::widget_trait::ime_mode_of_widget(&**w) != 0).unwrap_or(false)
        }).map(|fc| fc.id)
    }

    /// 声明式聚焦：内容子件写了 `focused: true` 时，使首个可编辑 Input/TextArea 获得焦点
    /// 并登记为 `focused_child`（键盘/IME 事件经宿主作用域转发给它）。
    pub fn focus_declared_input(&mut self) {
        self.clear_focus();
        for fc in &self.children {
            if let Ok(mut w) = fc.widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if !input.is_disabled && !input.is_readonly {
                        input.set_focused(true);
                        input.cursor = input.text.chars().count();
                        let wp = fc.widget.clone();
                        drop(w);
                        self.focused_child = Some(wp);
                        return;
                    }
                } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if !ta.is_readonly {
                        ta.set_focused(true);
                        let wp = fc.widget.clone();
                        drop(w);
                        self.focused_child = Some(wp);
                        return;
                    }
                }
            }
        }
    }

    pub fn has_focused_input(&self) -> bool {
        match self.focused_child.as_ref() {
            Some(wp) => match wp.lock() {
                Ok(w) => w.as_any().downcast_ref::<crate::component::widget::input::Input>()
                    .map(|i| i.is_focused).unwrap_or(false)
                    || w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>()
                        .map(|t| t.is_focused).unwrap_or(false),
                Err(_) => false,
            },
            None => false,
        }
    }

    /// 聚焦内容子组件的软键盘类型（1=单行 2=多行 3=数字 4=密码，0=无），供 registry 写入 ime_mode
    pub fn ime_mode(&self) -> u8 {
        if !self.is_visible {
            return 0;
        }
        if let Some(wp) = self.focused_child.as_ref()
            && let Ok(w) = wp.lock() {
                return crate::component::widget::widget_trait::ime_mode_of_widget(&**w);
            }
        0
    }

    /// 光标闪烁帧驱动，返回是否有可见性变化需重绘。
    pub fn tick_cursor(&mut self) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        if let Ok(mut w) = wp.lock() {
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                && input.is_focused { return input.tick_cursor(); }
            if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused { return ta.tick_cursor(); }
        }
        false
    }

    // ---- 属性读取辅助（镜像 dialog.rs）----

    fn is_layout_container(tag: &str) -> bool {
        matches!(tag, "Layout" | "VLayout" | "HLayout" | "Box" | "BoxLayout")
    }

    fn attr_px(c: &Component, key: &str) -> Option<f32> {
        c.attributes.get(key).and_then(|v| match v {
            AttrValue::Number(n, unit) => Some(match unit.as_deref() {
                Some("dp") => *n * 96.0 / 160.0,
                Some("pt") => *n * 96.0 / 72.0,
                _ => *n,
            }),
            _ => None,
        })
    }

    fn attr_weight(c: &Component, key: &str) -> Option<f32> {
        c.attributes.get(key).and_then(|v| match v {
            AttrValue::Weight(n) => Some(*n as f32),
            _ => None,
        })
    }

    fn is_match_parent(c: &Component, key: &str) -> bool {
        matches!(c.attributes.get(key), Some(AttrValue::MatchParent))
    }
}

impl Widget for FloatLayout {
    /// 交出内容区全部子件，供运行期态快照/回注递归下钻（与 Dialog/Drawer 同口径）。
    fn child_widget_entries(&self) -> Vec<(u64, crate::component::widget::widget_trait::WidgetPtr)> {
        self.inner_widget_entries()
    }

    // ===== 0.1.8 · F3：浮层内容子件临时主表化（与 Dialog/Drawer 同口径）=====
    // 此前 FloatLayout 仅用 `hit_content_child` 的 downcast 白名单转发 7 类子件，
    // 弹框内的 Select/Dropdown/Tooltip 等自绘 Overlay 子件无法展开与命中。
    // 交出全部内容子件后，`WidgetRegistry::begin_host_scope` 在事件派发期间把子件
    // 临时换入主表，通用链（含内嵌 Overlay 冒泡注册/注销）零改动即可服务全部组件。

    fn host_content_children(&self) -> Vec<(u64, crate::component::widget::widget_trait::WidgetPtr)> {
        self.children.iter().map(|fc| (fc.id, fc.widget.clone())).collect()
    }

    fn host_content_hit(&self, x: f32, y: f32) -> bool {
        if !self.is_visible || self.collapsed {
            return false;
        }
        self.children.iter().any(|fc| {
            let cx = self.x + fc.base_x;
            let cy = self.y + fc.base_y;
            x >= cx && x <= cx + fc.w && y >= cy && y <= cy + fc.h
        })
    }

    fn host_panel_contains(&self, x: f32, y: f32) -> bool {
        self.is_visible
            && x >= self.x && x <= self.x + self.width
            && y >= self.y && y <= self.y + self.height
    }

    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }
    fn render(&self, _render: &mut dyn Render) {
        // FloatLayout 主体不渲染，全部通过 Overlay 层渲染
    }

    /// 内容子件 id 明细：按建件时旁挂的 DSL `id:`（[`FloatChild::dsl_id`]）逐条交出，
    /// 并逐子件**继续下钻**（内容区再套容器时其内部件同样可命中）。
    fn inner_dsl_entries(&self) -> Vec<(String, WidgetPtr)> {
        let mut named: Vec<(String, WidgetPtr)> = self.children.iter()
            .filter(|fc| !fc.dsl_id.is_empty())
            .map(|fc| (fc.dsl_id.clone(), fc.widget.clone()))
            .collect();
        let all: Vec<WidgetPtr> = self.children.iter().map(|fc| fc.widget.clone()).collect();
        for w in all {
            if let Ok(cw) = w.lock() {
                named.extend(cw.inner_dsl_entries());
            }
        }
        named
    }

    ///  交出内容区命中可聚焦白名单的子件 id（供模态焦点域 `scope_ids`）：口径与 Dialog 一致，
    /// 按内容子件树序、命中 `focus_util::is_focusable_tag` 者入列、子件套容器时下钻（内部件不进主注册表）。
    fn focusable_inner_ids(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = Vec::new();
        for fc in &self.children {
            if crate::component::widget::focus_util::is_focusable_tag(&fc.tag) {
                ids.push(fc.id);
            }
            if let Ok(cw) = fc.widget.lock() {
                ids.extend(cw.focusable_inner_ids());
            }
        }
        ids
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

    /// 按 id 取内容子组件，供拖拽总线寻址 FloatLayout 内声明了
    /// `draggable`/`drop-target` 的组件（子件由本宿主创建并持有、不进主注册表）。
    /// 子件直接落在窗口坐标，折算量 `(0,0)`。
    fn dnd_inner_find(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        if let Some(fc) = self.children.iter().find(|fc| fc.id == id) {
            return Some((fc.widget.clone(), (0.0, 0.0)));
        }
        for fc in &self.children {
            if let Ok(cw) = fc.widget.lock()
                && let Some(found) = cw.dnd_inner_find(id) {
                    return Some(found);
                }
        }
        None
    }

    fn host_dnd_child_caps(&self) -> &[(u64, bool, bool)] {
        &self.content_dnd_caps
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
        None // FloatLayout 使用自定义点击处理
    }

    // ===== 浮层宿主统一钩子 =====

    fn overlay_host_state(&self) -> Option<crate::component::widget::widget_trait::OverlayHostState> {
        Some(crate::component::widget::widget_trait::OverlayHostState {
            kind: "FloatLayout",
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

    fn show_host_create_overlay(&mut self, id: u64, win_w: f32, win_h: f32) -> Option<OverlayEntry> {
        self.show();
        Some(self.create_overlay_entry(id, win_w, win_h))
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

    /// 空操作渲染器：仅满足 `handle_mouse_click` 的 `&mut dyn Render` 形参
    /// （本组测试无内容子件，命中判定不依赖绘制）。
    struct NoopRender;
    impl Render for NoopRender {
        fn draw_shape(&mut self, _shape: Shape) {}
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
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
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

    /// 可见面板：300×200 位于原点。
    fn visible_float() -> FloatLayout {
        let mut f = FloatLayout::new(0.0, 0.0, 300.0, 200.0);
        f.show();
        f
    }

    /// 收起球命中中心：collapse_center = (x+width-R-6, y+R+6)，命中半径 R+2
    fn ball_hit() -> (f32, f32) {
        (300.0 - COLLAPSE_R - 6.0, COLLAPSE_R + 6.0)
    }

    /// 默认可收起：点球收起为悬浮球（钉住默认值，防回归）。
    #[test]
    fn default_ball_collapses_panel() {
        let mut f = visible_float();
        let mut r = NoopRender;
        let (bx, by) = ball_hit();
        assert!(f.handle_mouse_click(bx, by, &mut r), "默认点收起球应命中面板");
        assert!(f.collapsed, "点击收起球后面板应收起为悬浮球");
    }

    /// `collapsible: false`：收起球禁用，点球区放行为拖拽移动，面板保持展开。
    #[test]
    fn collapsible_false_blocks_ball_click_and_falls_to_drag() {
        let mut f = visible_float();
        f.collapsible = false;
        let mut r = NoopRender;
        let (bx, by) = ball_hit();
        assert!(f.handle_mouse_click(bx, by, &mut r), "球区在面板内，点击仍算面板命中");
        assert!(!f.collapsed, "collapsible=false 点球不应收起");
        assert!(f.is_dragging, "球区放行后应落入拖拽移动分支");
    }

    /// `collapsible: false` 只关「收起」入口：已收起态点球仍应复展（否则无法还原）。
    #[test]
    fn collapsible_false_still_expands_from_ball() {
        let mut f = visible_float();
        f.collapsible = false;
        f.collapse(); // 程序化收起（如上一次会话遗留的收起态）
        let (bx, by) = (f.x + f.width / 2.0, f.y + f.height / 2.0);
        let mut r = NoopRender;
        assert!(f.handle_mouse_click(bx, by, &mut r), "收起态点球应复展");
        assert!(!f.collapsed, "点球后面板应复展");
        assert!((f.width - 300.0).abs() < 1e-4, "复展后应还原面板宽度");
    }

    /// 内容模板的 `padding-*` / `space` / `hidden` 与主布局同口径：
    /// 四边内边距生效（此前只认 `padding` 简写），hidden 兄弟不占位也不占 gap。
    #[test]
    fn content_honors_side_padding_space_and_skips_hidden() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn label(id: u64, h: f32) -> Component {
            let mut c = Component::new("Label".to_string());
            c.id = id;
            c.attributes.insert("height".to_string(), px(h));
            c
        }

        let mut hidden = label(622, 24.0);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut v = Component::new("VLayout".to_string());
        v.id = 920;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(label(621, 20.0));
        v.children.push(hidden);
        v.children.push(label(623, 30.0));

        let mut f = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        let mut host = Component::new("FloatLayout".to_string());
        host.children.push(v);
        f.build_content_children(&host, 0.0, 0.0, 320.0, 220.0);

        let rect = |id: u64| {
            let w = f.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        assert_eq!(rect(621), (10.0, 6.0, 306.0, 20.0), "内容框 = 浮窗 - 四边 padding");
        assert_eq!(rect(623).1, 38.0, "6 + 20 + space(12)：hidden 不占位也不占 gap");
        assert!(f.find_widget_by_id(622).is_none(), "hidden 子件不应建件");

        // `weight` 只由 key=="weight" 产生：此前误读成宽/高键，权重子件被当 32px 固定高。
        let mut grow = Component::new("VLayout".to_string());
        grow.id = 930;
        grow.children.push(label(631, 20.0));
        let mut weight_label = Component::new("Label".to_string());
        weight_label.id = 632;
        weight_label.attributes.insert("weight".to_string(), AttrValue::Weight(1));
        grow.children.push(weight_label);

        let mut f2 = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        let mut host2 = Component::new("FloatLayout".to_string());
        host2.children.push(grow);
        f2.build_content_children(&host2, 0.0, 0.0, 320.0, 220.0);
        let g = f2.find_widget_by_id(632).expect("权重子件应已建件");
        let g = g.lock().unwrap();
        let (gx, gy) = g.get_position();
        let (_, gh) = g.get_size();
        assert_eq!((gx, gy), (0.0, 20.0));
        assert!((gh - 200.0).abs() < 0.01, "weight:1 应吃掉剩余高 220 - 20，实际 {gh}");
    }

    ///  金标·FloatLayout：容器级 `gravity` 两条路径都要生效——多子隐式竖排取**宿主节点**
    /// 的声明（`build_content_children` 曾只收子件切片，这类声明无处可取），单子容器取容器自身。
    /// 简写词表只在主引擎 `locate.rs::gravity_pair` 一处，本容器不得再解析一次属性值。
    #[test]
    fn host_and_container_gravity_shift_content_children() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn narrow(id: u64) -> Component {
            let mut c = Component::new("Label".to_string());
            c.id = id;
            c.attributes.insert("width".to_string(), px(100.0));
            c.attributes.insert("height".to_string(), px(20.0));
            c
        }

        // 隐式竖排（交叉轴 = 水平）：宿主 gravity: center ⇒ x = (320-100)/2 = 110
        let mut host = Component::new("FloatLayout".to_string());
        host.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        host.children.push(narrow(731));
        host.children.push(narrow(732));
        let mut f = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f.build_content_children(&host, 0.0, 0.0, 320.0, 220.0);
        let w = f.find_widget_by_id(731).expect("隐式竖排子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 110.0, "宿主 gravity: center ⇒ x = (320-100)/2");

        // 单子 HLayout（交叉轴 = 垂直）：容器 gravity: center ⇒ y = (220-20)/2 = 100
        let mut short = Component::new("Label".to_string());
        short.id = 733;
        short.attributes.insert("width".to_string(), px(60.0));
        short.attributes.insert("height".to_string(), px(20.0));
        let mut row = Component::new("HLayout".to_string());
        row.id = 940;
        row.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        row.children.push(short);
        let mut row_host = Component::new("FloatLayout".to_string());
        row_host.children.push(row);
        let mut f2 = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f2.build_content_children(&row_host, 0.0, 0.0, 320.0, 220.0);
        let w = f2.find_widget_by_id(733).expect("横排容器内子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().1, 100.0, "HLayout gravity: center 应把矮子件垂直居中");

        // 零回归：不声明 ⇒ 贴内容框左上角，逐像素等于改造前。
        let mut bare = Component::new("FloatLayout".to_string());
        bare.children.push(narrow(734));
        bare.children.push(narrow(735));
        let mut f3 = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f3.build_content_children(&bare, 0.0, 0.0, 320.0, 220.0);
        let w = f3.find_widget_by_id(734).expect("未声明对齐的子件应已建件");
        assert_eq!(w.lock().unwrap().get_position(), (0.0, 0.0));
    }

    /// FloatLayout 同样必须注入继承底色（三类宿主同批，不分头修）。
    #[test]
    fn content_label_receives_the_inherited_bg() {
        use crate::component::widget::label::{BgSource, Label};
        let bg_of = |f: &FloatLayout, id: u64| -> (i32, u8, u8, u8, u8) {
            let w = f.find_widget_by_id(id).expect("内容 Label 应已建件");
            let g = w.lock().unwrap();
            let l = g.as_any().downcast_ref::<Label>().expect("应为 Label");
            match l.inherited_bg {
                Some(BgSource::Explicit(c)) => (0, c.red, c.green, c.blue, c.alpha),
                Some(BgSource::ThemeSurface) => (1, 0, 0, 0, 0),
                Some(BgSource::ThemeBackground) => (2, 0, 0, 0, 0),
                Some(BgSource::ThemeDialogBg) => (3, 0, 0, 0, 0),
                None => (-1, 0, 0, 0, 0),
            }
        };
        let mut lab = Component::new("Label".to_string());
        lab.id = 861;
        let mut host = Component::new("FloatLayout".to_string());
        host.attributes.insert("background-color".to_string(), AttrValue::Color("#f5f7fa".to_string()));
        host.children.push(lab);
        let mut f = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f.build_content_children(&host, 0.0, 0.0, 320.0, 220.0);
        assert_eq!(bg_of(&f, 861), (0, 0xf5, 0xf7, 0xfa, 255), "浮动面板内容 Label 必须继承到宿主底色");

        let mut bare_lab = Component::new("Label".to_string());
        bare_lab.id = 862;
        let mut bare = Component::new("FloatLayout".to_string());
        bare.children.push(bare_lab);
        let mut f2 = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f2.build_content_children(&bare, 0.0, 0.0, 320.0, 220.0);
        assert_eq!(bg_of(&f2, 862), (3, 0, 0, 0, 0), "无底浮动面板里的 Label 应按主题浮层底色播种");
    }

    /// 面板自身 resize 受 `max-width`/`max-height` 与 `min-width`/`min-height` 约束夹取。
    #[test]
    fn panel_resize_respects_min_and_max_constraints() {
        let mut f = visible_float();
        f.min_width = 160.0;
        f.min_height = 120.0;
        f.max_width = Some(280.0);
        f.max_height = Some(180.0);

        f.is_resizing = true;
        f.handle_mouse_move(1000.0, 1000.0);
        assert_eq!((f.width, f.height), (280.0, 180.0), "resize 上限应夹到 max-width/max-height");

        f.handle_mouse_move(20.0, 20.0);
        assert_eq!((f.width, f.height), (160.0, 120.0), "resize 下限应夹到 min-width/min-height");

        // 非法组合 min > max 时按 max 优先（与主布局引擎同口径）。
        f.min_width = 300.0;
        f.max_width = Some(240.0);
        f.handle_mouse_move(1000.0, 1000.0);
        assert_eq!(f.width, 240.0, "min > max 时宽度按 max 优先夹到 240，实际 {}", f.width);
    }

    /// 面板内容子件同样受 min/max 约束：`emit_vertical` 夹取后写入控件尺寸。
    #[test]
    fn content_children_respect_size_constraints() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        let mut label = Component::new("Label".to_string());
        label.id = 951;
        label.attributes.insert("width".to_string(), px(100.0));
        label.attributes.insert("min-width".to_string(), px(150.0));
        label.attributes.insert("height".to_string(), px(40.0));
        label.attributes.insert("max-height".to_string(), px(20.0));

        let mut v = Component::new("VLayout".to_string());
        v.id = 950;
        v.children.push(label);
        let mut host = Component::new("FloatLayout".to_string());
        host.children.push(v);

        let mut f = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f.build_content_children(&host, 0.0, 0.0, 320.0, 220.0);
        let w = f.find_widget_by_id(951).expect("内容子件应已建件");
        let w = w.lock().unwrap();
        let (sw, sh) = w.get_size();
        assert_eq!((sw, sh), (150.0, 20.0), "内容子件应按 min-width/max-height 夹取，实际 ({sw},{sh})");
    }

    /// 0.1.8 · F3：FloatLayout 内容子件（以 Select 为例）可经宿主作用域进入主表，
    /// 从而复用通用分发链与内嵌 Overlay 冒泡注册（弹框内下拉/提示不再失效）。
    #[test]
    fn float_layout_exposes_host_hooks_for_nested_overlay_children() {
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        let mut sel = Component::new("Select".to_string());
        sel.id = 8801;
        sel.attributes.insert("width".to_string(), px(120.0));
        sel.attributes.insert("height".to_string(), px(32.0));
        let mut host = Component::new("FloatLayout".to_string());
        host.children.push(sel);

        let mut f = FloatLayout::new(20.0, 30.0, 300.0, 200.0);
        f.show();
        f.build_content_children(&host, 20.0, 30.0, 300.0, 200.0);
        assert_eq!(f.host_content_children().len(), 1);
        assert!(f.host_content_hit(30.0, 40.0), "子件矩形内应命中作用域");
        assert!(!f.host_content_hit(250.0, 180.0), "面板留白不应进入子件作用域");
        assert!(f.host_panel_contains(250.0, 180.0), "滚轮/悬停按面板矩形判定");
        f.hide();
        assert!(!f.host_content_hit(30.0, 40.0), "隐藏后不应命中子件作用域");
    }
}
