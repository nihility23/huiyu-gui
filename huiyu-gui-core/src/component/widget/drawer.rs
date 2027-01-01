//! Drawer 侧滑抽屉组件
//! 从窗口边缘（left/right/top/bottom）滑出的面板，通过 Overlay 层渲染：
//! 全窗半透明遮罩 + 贴边面板 + 标题栏（含 ✕ 关闭按钮）+ 自定义内容子组件。
//! 镜像 Dialog 的「容器持真实子件 + 事件下钻 + Overlay 合成」范式，
//! 差异仅在：面板贴边定位（由 locate 按 placement 算好）、无内置确定/取消按钮、
//! 无标题栏拖动，关闭途径 = ✕ / 点遮罩（可关）/ Esc，统一派发 @close。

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
use crate::component::widget::widget_trait::{Widget, Clickable, OverlayEntry, OverlayRenderFn, OverlayClickFn, WidgetPtr, render_child_in_alpha};
// 内容子组件条目结构字段无 Dialog 专有语义（widget/id/基准坐标/尺寸/tag/@click handler），直接复用
use crate::component::widget::dialog::DialogChild;
use crate::event::event::{Event, EventType};
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 抽屉滑出方向（贴边轴）
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DrawerPlacement {
    Left,
    Right,
    Top,
    Bottom,
}

/// 通用侧滑抽屉结构体
pub struct Drawer {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub title: String,
    pub content: String,
    pub is_visible: bool,
    /// 滑出方向：left/right 全高、top/bottom 全宽（矩形由 locate 按 placement 预先算好）
    pub placement: DrawerPlacement,
    /// 点击遮罩（面板外部区域）是否关闭抽屉（`close-on-click-modal: false` 禁用）
    pub close_on_click_modal: bool,
    /// 是否显示并启用右上角 ✕ 关闭按钮（`closable: false` 隐藏并禁用；遮罩关闭不受影响）
    pub closable: bool,

    pub is_pressed: bool,
    pub is_hovered: bool,

    /// 标题栏高度
    pub title_bar_height: f32,

    pub background_color: Option<ColorStyle>,
    pub border_color: Option<String>,
    pub border_width: Option<f32>,

    /// 自定义内容子组件（在 Overlay 内渲染、事件下钻转发）
    pub content_children: Vec<DialogChild>,
    /// 内容子件声明的拖拽能力位 `(component.id, draggable, drop_target)`（advice §86 第1项）。
    pub content_dnd_caps: Vec<(u64, bool, bool)>,
    /// 内容子树的继承底色映射（`component.id → BgSource`）。
    ///
    /// Drawer 的子件同样不走主递归，故继承底色必须在本层重建时算好；口径与
    /// [`super::dialog::Dialog::content_bg_map`] 逐字一致（共用 `overlay_content_bg_map`）。
    pub content_bg_map: std::collections::HashMap<u64, crate::component::widget::label::BgSource>,
    /// 内容区绝对矩形 (x, y, w, h)，用于命中裁剪与重排
    pub content_rect: (f32, f32, f32, f32),
    /// Overlay 源 id（事件打标签用，= Drawer 的 component.id）
    pub drawer_id: u64,
    /// 当前聚焦的内容子组件（Input/TextArea 打字/按键转发目标）
    focused_child: Option<WidgetPtr>,
    /// 内容子组件冒泡的语义事件（@click/@change/@input，供 registry 取出后派发）
    pending_events: Vec<Event>,
}

impl Drawer {
    pub fn new(x: f32, y: f32, width: f32, height: f32, title: &str) -> Self {
        Self {
            x, y, width, height,
            title: title.to_string(),
            content: String::new(),
            is_visible: false,
            placement: DrawerPlacement::Right,
            close_on_click_modal: true,
            closable: true,
            is_pressed: false,
            is_hovered: false,
            title_bar_height: 36.0,
            background_color: None,
            border_color: None,
            border_width: None,
            content_children: Vec::new(),
            content_dnd_caps: Vec::new(),
            content_bg_map: std::collections::HashMap::new(),
            content_rect: (0.0, 0.0, 0.0, 0.0),
            drawer_id: 0,
            focused_child: None,
            pending_events: Vec::new(),
        }
    }

    pub fn set_content(&mut self, content: &str) {
        self.content = content.to_string();
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        // 显示时按当前面板原点重排内容子组件绝对坐标（首次布局或上次隐藏后坐标复位）
        self.position_children();
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
        // 关闭时清除内容子组件的输入焦点，避免残留在隐藏面板里
        self.clear_focus();
    }

    /// 处理鼠标点击，返回 Some(()) 表示抽屉已关闭，None 表示保持显示
    /// `render` 供内容子组件（Input/TextArea）按点击位置测量文本宽度以定位光标
    pub fn handle_mouse_click(&mut self, mx: f32, my: f32, render: &mut dyn Render) -> Option<()> {
        if !self.is_visible {
            return None;
        }

        self.is_pressed = true;

        // 检查关闭按钮区域（右上角 X，标题栏 chrome；`closable: false` 时禁用，落回面板内不关）
        let close_x = self.x + self.width - 30.0;
        let close_y = self.y + 5.0;
        if self.closable
            && mx >= close_x && mx <= close_x + 25.0 && my >= close_y && my <= close_y + 25.0
        {
            self.hide();
            return Some(());
        }

        // 命中内容区子件：换算到子件绝对矩形，downcast 分发（镜像 Dialog::hit_content_child）
        if self.hit_content_child(mx, my, render) {
            return None; // 内容交互不关闭抽屉
        }

        // 点击面板外部（遮罩区域）：按 close_on_click_modal 决定是否关闭
        let inside_panel = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;
        if !inside_panel {
            if self.close_on_click_modal {
                self.hide();
                return Some(());
            }
            return None; // 遮罩不可关：吞掉点击，保持抽屉显示
        }

        None
    }

    /// 命中并分发内容子组件点击。返回 true 表示命中某个子件（无论是否关闭）。
    fn hit_content_child(&mut self, mx: f32, my: f32, render: &mut dyn Render) -> bool {
        // 先按矩形定位命中子件的索引（免锁），再只对命中者加锁分发
        let hit_idx = self.content_children.iter().position(|dc| {
            let cx = self.x + dc.base_x;
            let cy = self.y + dc.base_y;
            mx >= cx && mx <= cx + dc.w && my >= cy && my <= cy + dc.h
        });
        let idx = match hit_idx {
            Some(i) => i,
            None => return false,
        };
        let wp = self.content_children[idx].widget.clone();
        let handler = self.content_children[idx].click_handler.clone();
        let cid = self.content_children[idx].id;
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
            use crate::operation::clickable::Clickable;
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
            // CheckBox：切换勾选并冒泡 @change
            // 事件 value 用 bool（与顶层 CheckBox 点击路径一致），不能用 "true"/"" 字符串：
            // 字符串会被 WidgetFactory::dispatch_event 的「handler 名兜底」当成处理函数名，
            // 进而在按下时立即触发 apply_attr_bindings，把尚未回写（MouseRelease 才 sync）的
            // 陈旧模型值 checked:{{...}} 推回组件，导致勾选被复位、表现为「点不中」。
            if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                checkbox.toggle();
                self.pending_events.push(
                    Event::new(EventType::Change, cid).with_value(checkbox.checked),
                );
                return true;
            }
            // Switch：切换并冒泡 @change（同上，value 用 bool 避免按下即被陈旧模型回推复位）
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
            // 与 Button 同口径派发 Click，value=handler；未声明者仍吞掉点击，防止误关闭。
            if let Some(h) = handler {
                self.pending_events.push(Event::new(EventType::Click, cid).with_value(h));
            }
            return true;
        }
        false
    }

    pub fn handle_mouse_release(&mut self) {
        self.is_pressed = false;
        // 内容子组件的按下态复位（Button 按住高亮 / Input 选区拖拽 / Slider 拖拽）
        for dc in &self.content_children {
            if let Ok(mut w) = dc.widget.lock() {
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

    /// 处理鼠标移动：仅更新 hover 状态（抽屉贴边固定，无面板拖动）
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if !self.is_visible {
            return;
        }
        self.is_hovered = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;
    }

    /// 创建 Overlay 条目（show 时调用）。抽屉恒为模态语义：
    /// bounds 覆盖全窗（点遮罩也能命中），click_fn 恒 true（registry 走 hover-only 移动路径）
    pub fn create_overlay_entry(&self, source_id: u64, window_width: f32, window_height: f32) -> OverlayEntry {
        let bounds = (0.0, 0.0, window_width, window_height);

        // 克隆渲染所需数据
        let x = self.x;
        let y = self.y;
        let width = self.width;
        let height = self.height;
        let title = self.title.clone();
        let content = self.content.clone();
        let title_bar_height = self.title_bar_height;
        // 面板背景/边框：支持纯色与渐变（渐变时边框改走一次描边）。
        let bg_opt = self.background_color.clone();
        let border_opt = self.border_color.clone();
        let bw_opt = self.border_width;
        // 是否绘制右上角 ✕ 关闭按钮
        let closable = self.closable;
        // 自定义内容子组件：克隆其 WidgetPtr（Arc 廉价克隆），在 Overlay 内按绝对坐标自绘。
        // 连 id 一起捕获——内层子件各自的 `opacity` 要独立生效，而 Overlay 渲染闭包
        // 拿不到主注册表，只能靠全局唯一真源按 id 取值（见 `render_child_in_alpha`）。
        let children: Vec<(u64, WidgetPtr)> = self.content_children.iter()
            .map(|dc| (dc.id, dc.widget.clone()))
            .collect();

        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let theme = crate::theme::get_theme();

            // 全窗半透明遮罩 - 使用渲染器的实际逻辑尺寸，确保覆盖整个窗口
            let (rw, rh) = render.get_logical_size();
            let mask_rect = Rectangle::new(0, 0, rw as i32, rh as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.dialog_mask_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, draw_attr)));

            // 抽屉面板主体
            let bg_style = bg_opt.clone().unwrap_or(ColorStyle::Color(theme.dialog_bg_color));
            let panel_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(panel_rect, draw_attr)));

            // 边框（纯色走 4 矩形；渐变走一次描边，端点由后端按包围盒计算）
            let border_style = border_opt.as_ref()
                .map(|s| crate::ui::gradient_util::resolve_paint(Some(s), theme.border_color))
                .unwrap_or(ColorStyle::Color(theme.border_color));
            let bw = bw_opt.unwrap_or(1.0);
            match border_style {
                ColorStyle::Color(bc) => {
                    let top = Rectangle::new(x as i32, y as i32, width as i32, bw as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(top, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                    let bottom = Rectangle::new(x as i32, (y + height - bw) as i32, width as i32, bw as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                    let left = Rectangle::new(x as i32, y as i32, bw as i32, height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(left, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                    let right = Rectangle::new((x + width - bw) as i32, y as i32, bw as i32, height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(right, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                }
                ColorStyle::Gradient(g) => {
                    let stroke_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(stroke_rect, DrawAttr::new().stroke_attr(StrokeAttr::new().line_width((bw.max(1.0)) as u32).color_style(ColorStyle::Gradient(g))))));
                }
                ColorStyle::None => {}
            }

            // 标题栏背景
            let title_rect = Rectangle::new(x as i32, y as i32, width as i32, title_bar_height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(title_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.dialog_title_bg_color))))));

            // 标题文本
            let title_text = Text::new((x + 12.0) as i32, (y + (title_bar_height - 16.0) / 2.0) as i32, title.clone())
                .with_font(Font::new(theme.font_family.clone(), 14.0));
            render.draw_shape(Shape::Text(ShapeAttr(title_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));

            // 关闭按钮 (X)（`closable: false` 时整块不绘）
            if closable {
                let close_x = x + width - 30.0;
                let close_y = y + (title_bar_height - 16.0) / 2.0;
                let close_size = 5.0_f32;
                let close_cx = close_x + 12.0;
                let close_cy = close_y + 8.0;
                let line_draw_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(theme.on_surface_color)));
                let line1 = Line {
                    p1: Point::new((close_cx - close_size) as i32, (close_cy - close_size) as i32),
                    p2: Point::new((close_cx + close_size) as i32, (close_cy + close_size) as i32),
                    width: 2.0,
                    color: theme.on_surface_color,
                };
                let line2 = Line {
                    p1: Point::new((close_cx + close_size) as i32, (close_cy - close_size) as i32),
                    p2: Point::new((close_cx - close_size) as i32, (close_cy + close_size) as i32),
                    width: 2.0,
                    color: theme.on_surface_color,
                };
                render.draw_shape(Shape::Line(ShapeAttr(line1, line_draw_attr.clone())));
                render.draw_shape(Shape::Line(ShapeAttr(line2, line_draw_attr)));
            }

            // 内容文本（无自定义子件时的纯文本展示）
            if !content.is_empty() {
                let content_text = Text::new((x + 20.0) as i32, (y + title_bar_height + 15.0) as i32, content.clone())
                    .with_font(Font::new(theme.font_family.clone(), 14.0));
                render.draw_shape(Shape::Text(ShapeAttr(content_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
            }

            // 自定义内容子组件：按绝对坐标在 Overlay 内自绘（子件已含自身 x/y，无需再偏移）。
            // 在遮罩/面板/标题栏之后绘制，确保内容显示在半透明遮罩之上。
            for (cid, child) in &children {
                if let Ok(w) = child.lock() {
                    render_child_in_alpha(&**w, render, *cid);
                }
            }
        });

        // 点击检测回调：模态语义，全窗命中
        let click_fn: OverlayClickFn = Box::new(move |_mx: f32, _my: f32| -> bool { true });

        OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds,
        }
    }

    // ======================== 自定义内容子组件 ========================

    /// 由 DSL 子节点构建内容子组件。
    ///
    /// Drawer 是浮层组件，其子节点不参与主布局引擎，故内容布局在此手动完成：
    /// - 单子为容器（VLayout/HLayout/Box）→ 直接作为内容模板铺满内容区；
    /// - 多子 → 隐式竖排（VLayout）。逐层递归算坐标，调 `create_widget` 生成子件实例，
    ///   记录相对面板原点的 `base_x/base_y` + `@click` 处理器名 + tag。构建后立即定位。
    ///
    /// 参数由「子件切片」改为**宿主节点**：隐式竖排本身就是一个流式容器，它的
    /// `gravity`/`justify-content` 声明只写在宿主身上，口径同
    /// [`super::dialog::Dialog::build_content_children`]。
    pub fn build_content_children(&mut self, host: &Component, cx: f32, cy: f32, cw: f32, ch: f32) {
        let children = &host.children;
        self.content_rect = (cx, cy, cw, ch);
        self.content_children.clear();
        self.content_dnd_caps.clear();
        // 同 Dialog —— 子件不走主递归，重建时必须重算一次继承底色。
        // 放在 `is_empty` 早退之前，重建后旧 id 随之失效。
        self.content_bg_map =
            crate::component::widget::widget_trait::overlay_content_bg_map(host);
        if children.is_empty() {
            return;
        }
        // 单子容器：以容器自身 space/padding 布局其子；多子：把整片视为隐式 VLayout
        if children.len() == 1 && Self::is_layout_container(&children[0].tag) {
            self.emit_subtree(&children[0], cx, cy, cw, ch, &mut Vec::new());
        } else {
            // 隐式竖排：space 默认 8，逐个子件按 VLayout 布局，容器级声明取宿主节点
            self.emit_vertical(EmitVerticalArgs { container: host, kids: children, x: cx, y: cy, w: cw, h: ch, space: 8.0, chain: &mut Vec::new() });
        }
        self.position_children();
    }

    /// 递归展开一棵子树：容器 → 布局其子；叶子 → create_widget 并登记内容子件条目。
    fn emit_subtree(&mut self, c: &Component, x: f32, y: f32, w: f32, h: f32, _chain: &mut Vec<String>) {
        // hidden 子树：不创建/不递归（级联）。宿主 emit_* 放置循环已另行跳过其 offset 以保证不占位。
        if huiyu_gui_ui::tree::locate::is_hidden_component(c) {
            return;
        }
        let tag = c.tag.as_str();
        if tag == "VLayout" || tag == "Box" || tag == "BoxLayout" {
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            // 四边内边距与主布局引擎同源（此前只认 `padding` 简写，页面上写的
            // `padding-left/top/right/bottom` 在抽屉内容里静默失效）。
            let (pl, pt, pr, pb) = layout_util::padding(c);
            self.emit_vertical(EmitVerticalArgs { container: c, kids: &c.children, x: x + pl, y: y + pt, w: (w - pl - pr).max(0.0), h: (h - pt - pb).max(0.0), space, chain: _chain });
        } else if tag == "HLayout" {
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            let (pl, pt, pr, pb) = layout_util::padding(c);
            self.emit_horizontal(EmitHorizontalArgs { container: c, kids: &c.children, x: x + pl, y: y + pt, w: (w - pl - pr).max(0.0), h: (h - pt - pb).max(0.0), space, chain: _chain });
        } else if layout_util::is_stack_family(tag) {
            // 同族扩散面：叠放族此前在本白名单里没有分支 ⇒ 掉到叶子分支，
            // 只建出容器自身（背景/边框照画）、页子件一个都不建。容器自身必须继续建出来（否则倒退），
            // 再按主引擎 `locate::calculate_box_layout` 的同一套叠放几何递归子件；未写高度的子件铺满内容盒。
            self.create_and_push(c, x, y, w, h);
            let kids = layout_util::stack_child_positions(c, x, y, w, h,
                |kid, _cw| layout_util::size_or(kid, "height", h));
            for (cx, cy, cw, ch, kid) in kids {
                self.emit_subtree(kid, cx, cy, cw, ch, _chain);
            }
        } else {
            // 叶子：尺寸已由父级（emit_vertical / emit_horizontal）按
            // `width`/`height` → `match_parent` → `weight` 的顺序解析完毕，这里直接沿用。
            // 若再按声明值重读一遍，`height: 0 weight: 1` 这类写法会被压成 0 高（weight 白算），
            // 与主布局引擎 / Tab 页模板 / Splitter 面板的口径不一致。
            self.create_and_push(c, x, y, w, h);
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
                // match_parent 不参与权重/固定累加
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

    /// 横排布局（HLayout 语义）：space + weight / match_parent 分宽，剩余宽度按 match_parent 平分
    ///
    /// 子件尺寸经 `layout_util::size_or`：显式像素 > `wrap_content` 内容测量 > 兜底，
    /// 与主布局引擎同源；把 `wrap_content` 当成「没写宽度」落到 80/40 会压文字类子件。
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
            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）。
            if placed > 0 {
                child_x += space + extra_gap;
            }
            let child_y = y + layout_util::v_shift(kid, container, "top", h, child_h);
            self.emit_subtree(kid, child_x, child_y, child_w, child_h, chain);
            child_x += child_w;
        }
    }

    /// 创建单个叶子子件并按面板原点记录基准坐标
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
            self.content_children.push(DialogChild {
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

    /// 把内容子组件按当前面板原点重排到绝对坐标（show / resize 重建后调用）
    pub fn position_children(&mut self) {
        let ox = self.x;
        let oy = self.y;
        for dc in &mut self.content_children {
            let ax = ox + dc.base_x;
            let ay = oy + dc.base_y;
            if let Ok(mut w) = dc.widget.lock() {
                w.set_position(ax, ay);
            }
        }
    }

    /// 取出并清空内容子组件冒泡的语义事件（供 registry 在派发点击/打字后消费）
    pub fn take_pending_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.pending_events)
    }

    /// 通过 component id 在内容子组件中查找 widget（供数据绑定/属性下钻）
    pub fn find_widget_by_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        self.content_children.iter().find(|dc| dc.id == widget_id).map(|dc| dc.widget.clone())
    }

    /// 返回所有内容子组件的 (id, widget) 列表（供 registry 重建时收集数据绑定）
    pub fn inner_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
        self.content_children.iter().map(|dc| (dc.id, dc.widget.clone())).collect()
    }

    /// 下钻设置内容子组件属性（{{}} 绑定推送到 Drawer 内部组件时经 registry 兜底调用）
    pub fn set_inner_widget_attr(&mut self, widget_id: u64, attr_name: &str, value: &str) -> bool {
        if let Some(dc) = self.content_children.iter_mut().find(|dc| dc.id == widget_id) {
            if let Ok(mut w) = dc.widget.lock() {
                crate::component::widget::widget_trait::set_widget_attr_with_common(&mut **w, attr_name, value);
            }
            return true;
        }
        false
    }

    /// 清除内容子组件的输入焦点
    fn clear_focus(&mut self) {
        self.clear_focus_except(None);
    }

    /// 清除除 `keep` 外所有内容子组件的输入焦点（同一时刻只有一个输入源）
    fn clear_focus_except(&mut self, keep: Option<&WidgetPtr>) {
        for dc in &self.content_children {
            if let Some(k) = keep
                && std::sync::Arc::ptr_eq(k, &dc.widget) {
                    continue;
                }
            if let Ok(mut w) = dc.widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && input.is_number {
                        let before = input.text.clone();
                        input.normalize_number();
                        if input.text != before && dc.id != 0 {
                            let v = input.text.clone();
                            self.pending_events.push(Event::new(EventType::Change, dc.id).with_value(v));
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

    /// 转发字符输入到聚焦的内容子组件（Input/TextArea）。返回是否命中。
    pub fn handle_char_input(&mut self, c: char) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        let cid = self.content_children.iter().find(|dc| std::sync::Arc::ptr_eq(&dc.widget, &wp)).map(|dc| dc.id).unwrap_or(0);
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
        let cid = self.content_children.iter().find(|dc| std::sync::Arc::ptr_eq(&dc.widget, &wp)).map(|dc| dc.id).unwrap_or(0);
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
        let cid = self.content_children.iter().find(|dc| std::sync::Arc::ptr_eq(&dc.widget, &wp)).map(|dc| dc.id).unwrap_or(0);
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

    /// 当前持有文本焦点的内容子件。
    ///
    /// 焦点态现在存于**子件自身**（registry 把子件临时主表化后走通用链置位），
    /// 旧的 `focused_child` 只在「作用域未生效 → 回退逐类型 downcast 分发」时才写，故优先尊重它、
    /// 否则按子件自述（[`ime_mode_of_widget`]）扫描。光标闪烁 / 软键盘类型 / IME 转发都以此为源。
    fn focused_child_ptr(&self) -> Option<WidgetPtr> {
        if let Some(wp) = self.focused_child.as_ref() {
            let alive = wp
                .lock()
                .map(|w| crate::component::widget::widget_trait::ime_mode_of_widget(&**w) != 0)
                .unwrap_or(false);
            if alive {
                return Some(wp.clone());
            }
        }
        self.content_children
            .iter()
            .find(|dc| {
                dc.widget
                    .lock()
                    .map(|w| crate::component::widget::widget_trait::ime_mode_of_widget(&**w) != 0)
                    .unwrap_or(false)
            })
            .map(|dc| dc.widget.clone())
    }

    /// 当前聚焦的内容子组件是否为文本输入（供 registry 判定是否有输入焦点）
    pub fn has_focused_input(&self) -> bool {
        self.focused_child_ptr().is_some()
    }

    /// 聚焦内容子组件的软键盘类型（1=单行 2=多行 3=数字 4=密码，0=无），供 registry 写入 ime_mode
    pub fn ime_mode(&self) -> u8 {
        if !self.is_visible {
            return 0;
        }
        if let Some(wp) = self.focused_child_ptr()
            && let Ok(w) = wp.lock() {
                return crate::component::widget::widget_trait::ime_mode_of_widget(&**w);
            }
        0
    }

    /// 光标闪烁帧驱动（转发给聚焦的文本输入），返回是否有可见性变化需重绘
    pub fn tick_cursor(&mut self) -> bool {
        let wp = match self.focused_child_ptr() {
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

    // ---- 属性读取辅助（镜像 dialog.rs 的 px/weight/match_parent 语义）----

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

impl Widget for Drawer {
    /// 交出内容区全部子件，供运行期态快照/回注递归下钻（与 Dialog 同口径）。
    fn child_widget_entries(&self) -> Vec<(u64, crate::component::widget::widget_trait::WidgetPtr)> {
        self.inner_widget_entries()
    }
    fn render(&self, _render: &mut dyn Render) {
        // Drawer 主体不渲染，全部通过 Overlay 层渲染
    }

    /// 内容子件 id 明细：按建件时旁挂的 DSL `id:`（[`DialogChild::dsl_id`]）逐条交出，
    /// 并逐子件**继续下钻**（内容区再套容器时其内部件同样可命中）。
    fn inner_dsl_entries(&self) -> Vec<(String, WidgetPtr)> {
        let mut named: Vec<(String, WidgetPtr)> = self.content_children.iter()
            .filter(|dc| !dc.dsl_id.is_empty())
            .map(|dc| (dc.dsl_id.clone(), dc.widget.clone()))
            .collect();
        let all: Vec<WidgetPtr> = self.content_children.iter().map(|dc| dc.widget.clone()).collect();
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
        for dc in &self.content_children {
            if crate::component::widget::focus_util::is_focusable_tag(&dc.tag) {
                ids.push(dc.id);
            }
            if let Ok(cw) = dc.widget.lock() {
                ids.extend(cw.focusable_inner_ids());
            }
        }
        ids
    }
    ///  交出内容子件（供 registry 在一次事件派发内将其**临时主表化**）：
    /// 宿主不感知子件类型，registry 拿到子件后走那条已给 35+ 组件条了分支的通用链，
    /// 因而抽屉里不再需要逐类型 downcast 转发（也自动能用上子件自己的下拉/日期浮层）。
    fn host_content_children(&self) -> Vec<(u64, WidgetPtr)> {
        self.content_children.iter().map(|dc| (dc.id, dc.widget.clone())).collect()
    }

    /// 命中口径与 `Self::hit_content_child` 逐字一致：子件坐标已是窗口绝对坐标
    ///（= 面板原点 + `base_x/base_y`，见 [`Self::position_children`]），无需再加宿主偏移。
    fn host_content_hit(&self, x: f32, y: f32) -> bool {
        if !self.is_visible {
            return false;
        }
        self.content_children.iter().any(|dc| {
            let cx = self.x + dc.base_x;
            let cy = self.y + dc.base_y;
            x >= cx && x <= cx + dc.w && y >= cy && y <= cy + dc.h
        })
    }

    /// 面板矩形（不含遮罩）：滚轮/悬停据此判定是否进入作用域——遮罩上的滚轮不该抢子件的滚动。
    fn host_panel_contains(&self, x: f32, y: f32) -> bool {
        self.is_visible
            && x >= self.x && x <= self.x + self.width
            && y >= self.y && y <= self.y + self.height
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

    /// 按 id 取内容子组件，供拖拽总线寻址 Drawer 内声明了 `draggable`/`drop-target`
    /// 的组件（子件由本宿主创建并持有、不进主注册表）。子件直接落在窗口坐标，折算量 `(0,0)`。
    fn dnd_inner_find(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        if let Some(dc) = self.content_children.iter().find(|dc| dc.id == id) {
            return Some((dc.widget.clone(), (0.0, 0.0)));
        }
        for dc in &self.content_children {
            if let Ok(cw) = dc.widget.lock()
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        None // Drawer uses custom click handling
    }

    // ===== 浮层宿主统一钩子 =====
    //
    // Drawer 位置由锚点方向推算（top/left/right/bottom + 尺寸），没有拖拽语义，
    // 快照只认领显隐（x/y 填 0，restore 不回写坐标）。

    fn overlay_host_state(&self) -> Option<crate::component::widget::widget_trait::OverlayHostState> {
        Some(crate::component::widget::widget_trait::OverlayHostState {
            kind: "Drawer",
            is_visible: self.is_visible,
            x: 0.0,
            y: 0.0,
            dragged: false,
        })
    }

    fn apply_overlay_host_state(&mut self, state: &crate::component::widget::widget_trait::OverlayHostState) {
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

    /// 可见抽屉：右侧滑出 300×400，位于原点。
    fn visible_drawer() -> Drawer {
        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "抽屉");
        d.show();
        d
    }

    /// ✕ 关闭按钮命中中心：close_x = x+width-30, close_y = y+5, 25×25
    fn close_hit() -> (f32, f32) {
        (300.0 - 30.0 + 12.0, 5.0 + 12.0)
    }

    /// 默认可关：✕ 与点遮罩两条路径都关闭（钉住两个开关的默认值，防回归）。
    #[test]
    fn default_close_paths_work() {
        let mut r = NoopRender;
        let mut d = visible_drawer();
        let (cx, cy) = close_hit();
        assert_eq!(d.handle_mouse_click(cx, cy, &mut r), Some(()), "默认点 ✕ 应关闭");
        assert!(!d.is_visible);

        let mut d = visible_drawer();
        assert_eq!(
            d.handle_mouse_click(-10.0, 200.0, &mut r),
            Some(()),
            "默认点遮罩（面板外）应关闭"
        );
        assert!(!d.is_visible);
    }

    /// `closable: false`：✕ 区点击被禁用（落回面板内不关），抽屉保持显示。
    #[test]
    fn closable_false_blocks_close_button_click() {
        let mut d = visible_drawer();
        d.closable = false;
        let mut r = NoopRender;
        let (cx, cy) = close_hit();
        assert!(d.handle_mouse_click(cx, cy, &mut r).is_none(), "closable=false 点 ✕ 不应关闭");
        assert!(d.is_visible, "点击 ✕ 区后抽屉应保持显示");
    }

    /// `close_on_click_modal: false`：点遮罩不再关闭（吞掉点击），但 ✕ 关闭路径不受影响。
    #[test]
    fn close_on_click_modal_false_blocks_mask_but_x_still_closes() {
        let mut d = visible_drawer();
        d.close_on_click_modal = false;
        let mut r = NoopRender;
        assert!(
            d.handle_mouse_click(-10.0, 200.0, &mut r).is_none(),
            "close_on_click_modal=false 点遮罩不应关闭"
        );
        assert!(d.is_visible, "点遮罩后抽屉应保持显示");
        let (cx, cy) = close_hit();
        assert_eq!(
            d.handle_mouse_click(cx, cy, &mut r),
            Some(()),
            "✕ 关闭不应受 close_on_click_modal 影响"
        );
        assert!(!d.is_visible);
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

        let mut hidden = label(612, 24.0);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut v = Component::new("VLayout".to_string());
        v.id = 910;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(label(611, 20.0));
        v.children.push(hidden);
        v.children.push(label(613, 30.0));

        // 内容区 (0,44,300,300)：单子容器按自身 space/padding 铺进内容区
        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        let mut host = Component::new("Drawer".to_string());
        host.children.push(v);
        d.build_content_children(&host, 0.0, 44.0, 300.0, 300.0);

        let rect = |id: u64| {
            let w = d.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        assert_eq!(rect(611), (10.0, 50.0, 286.0, 20.0), "内容框 = 内容区 - 四边 padding");
        assert_eq!(rect(613).1, 82.0, "50 + 20 + space(12)：hidden 不占位也不占 gap");
        assert!(d.find_widget_by_id(612).is_none(), "hidden 子件不应建件");
    }

    /// `weight: 1` 子件在抽屉内容区也吃掉余高：声明里的 `height: 0` 只是占位写法，
    /// 不能反过来把父级分到的份额压成 0（与主布局 / Tab 页模板 / Splitter 面板同口径）。
    #[test]
    fn content_honors_weight_children() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }

        let mut fixed = Component::new("Label".to_string());
        fixed.id = 621;
        fixed.attributes.insert("height".to_string(), px(20.0));

        let mut grown = Component::new("Label".to_string());
        grown.id = 622;
        grown.attributes.insert("height".to_string(), px(0.0));
        // `weight: 1` 在 tokenizer 里走专门分支，落成 AttrValue::Weight（不是 Number）。
        grown.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut v = Component::new("VLayout".to_string());
        v.id = 911;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(fixed);
        v.children.push(grown);

        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        let mut host = Component::new("Drawer".to_string());
        host.children.push(v);
        d.build_content_children(&host, 0.0, 44.0, 300.0, 300.0);

        let w = d.find_widget_by_id(622).expect("weight 子件应已建件");
        let w = w.lock().unwrap();
        let (x, y) = w.get_position();
        let (sw, sh) = w.get_size();
        // 内容框高 286（300 − 顶 6 − 底 8）：286 − 固定 20 − gap 12 = 254 全给 weight 子件
        assert_eq!((x, y, sw, sh), (10.0, 82.0, 286.0, 254.0), "weight 子件应吃满余高");
    }

    ///  金标·Drawer：多子**隐式竖排**的容器级 `gravity` 只能落在宿主节点上。
    /// `build_content_children` 曾只收子件切片，这类声明无处可取，等于「写了不响」；
    /// 取值与算式走主引擎同一出口，简写在 `locate.rs::gravity_pair` 只此一处。
    #[test]
    fn host_gravity_shifts_implicit_flow_children() {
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

        let mut host = Component::new("Drawer".to_string());
        host.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        host.children.push(narrow(721));
        host.children.push(narrow(722));
        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d.build_content_children(&host, 0.0, 44.0, 300.0, 300.0);
        for id in [721u64, 722] {
            let w = d.find_widget_by_id(id).expect("隐式竖排子件应已建件");
            assert_eq!(w.lock().unwrap().get_position().0, 100.0, "宿主 gravity: center ⇒ x = (300-100)/2");
        }

        // 零回归：宿主与子件都不声明 ⇒ 贴内容框左缘，逐像素等于改造前。
        let mut bare = Component::new("Drawer".to_string());
        bare.children.push(narrow(723));
        bare.children.push(narrow(724));
        let mut d2 = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d2.build_content_children(&bare, 0.0, 44.0, 300.0, 300.0);
        let w = d2.find_widget_by_id(723).expect("未声明对齐的子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 0.0);
    }

    ///  金标·Drawer（主轴档）：隐式竖排的主轴是**垂直**方向，`justify-content` 的算式
    /// 与主引擎 G1 完全同源（余量 = 内容框高 − 固定高 − gap 合计，第 k 件位移 = `lead + gap×k`）。
    /// 这里钉三档：`center` 前置一半余量、`space-between` 把余量铺进缝里、
    /// 存在 `weight` 子件时**整体不分布**——余量已被权重吃满，再分布就是双重分配。
    #[test]
    fn host_justify_content_distributes_implicit_flow_slack() {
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
        /// 内容框 300×300、两枚 20px 子件、隐式竖排缺省 `space: 8` ⇒ 余量恒 252。
        fn host(justify: &str, weighted: bool) -> Component {
            let mut host = Component::new("Drawer".to_string());
            host.attributes.insert("justify-content".to_string(), AttrValue::String(justify.to_string()));
            host.children.push(narrow(if weighted { 741 } else { 731 }));
            if weighted {
                let mut grow = Component::new("Label".to_string());
                grow.id = 742;
                grow.attributes.insert("width".to_string(), px(100.0));
                grow.attributes.insert("height".to_string(), px(0.0));
                grow.attributes.insert("weight".to_string(), AttrValue::Weight(1));
                host.children.push(grow);
            } else {
                host.children.push(narrow(732));
            }
            host
        }

        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d.build_content_children(&host("center", false), 0.0, 44.0, 300.0, 300.0);
        let y = |d: &Drawer, id: u64| d.find_widget_by_id(id).expect("子件应已建件").lock().unwrap().get_position().1;
        assert_eq!((y(&d, 731), y(&d, 732)), (170.0, 198.0), "center ⇒ 前置 252/2，第二枚仍只加 gap 8");

        let mut between = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        between.build_content_children(&host("space-between", false), 0.0, 44.0, 300.0, 300.0);
        assert_eq!(
            (y(&between, 731), y(&between, 732)),
            (44.0, 324.0),
            "space-between ⇒ 首件贴顶、末件下缘贴内容框底（44 + 300 = 344）"
        );

        // 互斥：weight 子件在场 ⇒ 一件都不位移，余量全给权重（见 content_honors_weight_children）
        let mut weighted = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        weighted.build_content_children(&host("center", true), 0.0, 44.0, 300.0, 300.0);
        assert_eq!(y(&weighted, 741), 44.0, "有 weight 子件 ⇒ justify 整体退化为 start");
    }

    /// Drawer 与 Dialog 同构地必须真的注入继承底色。
    /// 同一缺口在两个宿主里各存一份断言，否则只修有截图的那一个会复发（点名的就是这个）。
    #[test]
    fn content_label_receives_the_inherited_bg() {
        use crate::component::widget::label::{BgSource, Label};
        let bg_of = |d: &Drawer, id: u64| -> (i32, u8, u8, u8, u8) {
            let w = d.find_widget_by_id(id).expect("内容 Label 应已建件");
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
        lab.id = 851;
        let mut host = Component::new("Drawer".to_string());
        host.attributes.insert("background-color".to_string(), AttrValue::Color("#f5f7fa".to_string()));
        host.children.push(lab);
        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d.build_content_children(&host, 0.0, 44.0, 300.0, 300.0);
        assert_eq!(bg_of(&d, 851), (0, 0xf5, 0xf7, 0xfa, 255), "抽屉内容 Label 必须继承到宿主底色");

        // 未声明底色 ⇒ ThemeDialogBg（与面板本体那笔 `unwrap_or(dialog_bg_color)` 同源、不烘死）
        let mut bare_lab = Component::new("Label".to_string());
        bare_lab.id = 852;
        let mut bare = Component::new("Drawer".to_string());
        bare.children.push(bare_lab);
        let mut d2 = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d2.build_content_children(&bare, 0.0, 44.0, 300.0, 300.0);
        assert_eq!(bg_of(&d2, 852), (3, 0, 0, 0, 0), "无底抽屉里的 Label 应按主题浮层底色播种");
    }
}
