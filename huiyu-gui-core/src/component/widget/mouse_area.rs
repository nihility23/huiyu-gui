//! 鼠标区域组件（MouseArea）
//! 仿照 QML `MouseArea`：一个**本身不可见**（可选调试底色/边框）的矩形区域，
//! 覆盖在其它内容之上或占位排布，专门用于捕获并转发鼠标交互事件，而不承担绘制职责。
//!
//! 与 [`crate::component::widget::canvas::Canvas`] 复用同一套「区域 → 局部坐标」鼠标派发
//! 机制（`@mousedown`/`@mousedrag`/`@mouseup`/`@mousemove`），并额外补齐 QML MouseArea 的
//! 语义信号：`@click`（onClicked）、`@doubleclick`（onDoubleClicked）、`@wheel`（onWheel）、
//! `@mouseenter`/`@entered`（onEntered）、`@mouseleave`/`@exited`（onExited）、
//! `@contextmenu`（右键，经全局右键派发）。
//!
//! 事件携带值统一为 `"x,y"` 形式的**区域左上角局部坐标**（与 Canvas 语义一致），
//! `@wheel` 额外携带滚动增量 `"x,y,delta"`。应用层 `#[callback]` 据此自行维护交互状态，
//! MouseArea 结构体保持近似无状态（仅记录按下态与 containsMouse，供事件序列判定）。
//!
//! DSL 属性：
//! - `enabled`：是否接受交互（默认 `true`）。QML `enabled`。
//! - `hover-enabled`：是否开启悬停信号 `@mousemove`/`@mouseenter`/`@mouseleave`（默认 `false`）。QML `hoverEnabled`。
//! - `accepted-buttons`：接受的鼠标按键 `"left"`/`"right"`/`"all"`（默认 `"left"`，仅决定按下/点击信号；右键恒经 `@contextmenu` 派发）。
//! - `event-throttle`：高频 `@mousedrag`/`@mousemove` 前缘节流间隔（毫秒，默认 `0`=不节流）。
//! - 可选 `background-color`/`border-*`（默认为空 → 完全透明，仅用于调试可视化命中区域）。

use crate::component::widget::widget_trait::{RuntimeState, Widget};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_ui::style::color_style::ColorStyle;

/// 鼠标区域结构体。默认不可见，仅用于捕获鼠标事件。
pub struct MouseArea {
    /// UI 声明的 id 名（多区域场景按此分发各自的回调）
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 可选调试底色（默认 None → 透明）
    pub background_color: Option<ColorStyle>,
    /// 可选调试边框（默认 None）
    pub border_color: Option<ColorStyle>,
    pub border_width: Option<f32>,
    pub border_radius: f32,
    /// QML `enabled`：为 false 时不派发任何按下/拖拽/抬起/点击/双击/滚轮/悬停信号
    pub enabled: bool,
    /// QML `hoverEnabled`：控制 `@mousemove`/`@mouseenter`/`@mouseleave` 是否触发
    pub hover_enabled: bool,
    /// QML `acceptedButtons`：`"left"` / `"right"` / `"all"`（仅决定按下/点击/拖拽/抬起信号）
    pub accepted_buttons: String,
    /// 高频 `@mousedrag`/`@mousemove` 前缘节流间隔（毫秒），0 表示不节流
    pub event_throttle_ms: u64,
    /// 运行时：鼠标当前是否位于区域内（QML `containsMouse`），由悬停派发维护
    pub contains_mouse: bool,
    /// 运行时：是否处于按下态（一次「按下-拖拽-抬起」序列期间为 true）
    pub is_pressed: bool,
    /// 运行时：本次按下后是否已进入拖拽态（收到过 @mousedrag）；抬起/失配补发收尾时复位
    pub is_dragging: bool,
}

impl MouseArea {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: String::new(),
            x, y, width, height,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 0.0,
            enabled: true,
            hover_enabled: false,
            accepted_buttons: "left".to_string(),
            event_throttle_ms: 0,
            contains_mouse: false,
            is_pressed: false,
            is_dragging: false,
        }
    }

    /// 坐标是否落在区域矩形内。
    pub fn is_inside(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.width && y >= self.y && y <= self.y + self.height
    }

    /// 是否接受左键按下（据 accepted_buttons 与 enabled）。
    pub fn accepts_left_press(&self) -> bool {
        self.enabled
            && (self.accepted_buttons == "left"
                || self.accepted_buttons == "all"
                || self.accepted_buttons.eq_ignore_ascii_case("all"))
    }

    /// 按下命中：若区域内且接受左键 → 记录按下态并返回局部坐标 `(lx, ly)`。
    pub fn try_press(&mut self, x: f32, y: f32) -> Option<(f32, f32)> {
        if self.accepts_left_press() && self.is_inside(x, y) {
            self.is_pressed = true;
            self.is_dragging = false;
            Some((x - self.x, y - self.y))
        } else {
            None
        }
    }

    /// 悬停命中：若开启 hover 且 enabled 且区域内 → 更新 containsMouse 并返回局部坐标。
    pub fn try_hover(&mut self, x: f32, y: f32) -> Option<(f32, f32)> {
        if self.enabled && self.hover_enabled {
            let inside = self.is_inside(x, y);
            self.contains_mouse = inside;
            if inside {
                return Some((x - self.x, y - self.y));
            }
        }
        None
    }

    /// 区域是否参与悬停命中判定（enabled && hover_enabled），用于进入/离开状态机。
    pub fn hover_active(&self) -> bool {
        self.enabled && self.hover_enabled
    }
}

/// 整树重建时搬运的 MouseArea 交互态：拖拽中回调改绑定文本会触发 `build_widgets_for_view_sync`，
/// 若新实例从 `is_pressed=false` 起步，则随后的 `MouseUp` 找不到拖拽目标、`@mouseup` 丢失，
/// 且悬停态复位会重复派发 `@mouseenter`。
pub struct MouseAreaRuntimeState {
    pub contains_mouse: bool,
    pub is_pressed: bool,
    pub is_dragging: bool,
}

impl Widget for MouseArea {
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }
    fn render(&self, render: &mut dyn Render) {
        // 默认完全透明：仅在声明了调试底色/边框时绘制，否则区域不可见、仅拦截鼠标。
        if let Some(bg_style) = self.background_color.clone() {
            let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)));
        }
        if let Some(border_style) = self.border_color.clone() {
            let bw = self.border_width.unwrap_or(1.0);
            let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(bw.max(1.0) as u32).color_style(border_style));
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)));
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

    /// 声明为可交互：其矩形需被 ScrollView / Tab 命中并转发鼠标事件，
    /// 使区域内的按下/拖拽/抬起/悬停/滚轮在滚动容器内同样生效（与 Canvas 一致）。
    fn is_interactive(&self) -> bool {
        true
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "enabled" => self.enabled = value.parse::<bool>().unwrap_or(true),
            "hover-enabled" => self.hover_enabled = value.parse::<bool>().unwrap_or(false),
            "accepted-buttons" => self.accepted_buttons = value.to_string(),
            "event-throttle" => self.event_throttle_ms = value.parse::<u64>().unwrap_or(0),
            _ => crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value),
        }
    }

    fn runtime_state_snapshot(&self, _bound_attrs: &[String]) -> Option<RuntimeState> {
        if self.contains_mouse || self.is_pressed || self.is_dragging {
            Some(Box::new(MouseAreaRuntimeState {
                contains_mouse: self.contains_mouse,
                is_pressed: self.is_pressed,
                is_dragging: self.is_dragging,
            }))
        } else {
            None
        }
    }

    fn restore_runtime_state(&mut self, state: RuntimeState) {
        if let Some(s) = state.downcast_ref::<MouseAreaRuntimeState>() {
            self.contains_mouse = s.contains_mouse;
            self.is_pressed = s.is_pressed;
            self.is_dragging = s.is_dragging;
        }
    }
}
