//! 通用对话框模块
//! 支持模态/非模态对话框，通过 Overlay 层渲染，可覆盖兄弟组件

use crate::component::widget::layout_util;
use crate::component::widget::widget_trait::{Widget, Clickable, OverlayEntry, OverlayRenderFn, OverlayClickFn, WidgetPtr, render_child_in_alpha};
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

/// 对话框结果枚举
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DialogResult {
    None,
    Confirm,
    Cancel,
    Close,
}

/// 对话框自定义内容子组件条目
///
/// Dialog 是浮层组件（其子节点不参与主布局引擎），内容子组件由 Dialog 内部
/// 手动布局并持有（不进主 `WidgetRegistry`），在 Overlay 的 `render_fn` 内渲染、
/// 事件从 registry 下钻转发进 Dialog。镜像 ScrollView/TabControl 的「容器持真实子件 +
/// 事件下钻」范式，仅把「基础层渲染」换成「Overlay 内渲染」。
pub struct DialogChild {
    /// 子组件实例（可 Send，能捕获进 Overlay 闭包渲染）
    pub widget: WidgetPtr,
    /// 子组件的 component.id（事件源 id，供 callback_handlers / 数据绑定按 id 命中）
    pub id: u64,
    /// 模板上声明的 DSL `id:` 字符串（无则空串）。
    /// 内容子件不进主注册表，按 id 寻址只能靠宿主自持这份明细
    /// （见 [`Widget::inner_dsl_entries`]）；直接取模板属性而非 `Widget::dsl_id()`，
    /// 故任何 tag 写了 `id:` 即可命中。Drawer 复用本结构。
    pub dsl_id: String,
    /// 相对对话框原点的基准 X（拖拽/复位时按 `dialog.x + base_x` 重算绝对坐标）
    pub base_x: f32,
    /// 相对对话框原点的基准 Y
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

/// 通用对话框结构体
pub struct Dialog {
    /// 组件名称标识（供 [`find_dialog_id_by_name`](crate::component::widget::widget_trait::WidgetRegistry::find_dialog_id_by_name)
    /// 按名显隐；DSL 里用 `name: "xxx"` 声明，与 Popup/FloatLayout/SpeedDial 的 `name` 同口径）
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub title: String,
    pub content: String,
    pub is_visible: bool,
    pub is_modal: bool,
    pub result: DialogResult,

    pub is_pressed: bool,
    pub is_hovered: bool,

    pub is_dragging: bool,
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    pub drag_start_dialog_x: f32,
    pub drag_start_dialog_y: f32,

    /// 标题栏高度
    pub title_bar_height: f32,
    /// 按钮区域高度
    pub button_area_height: f32,

    pub background_color: Option<ColorStyle>,
    pub border_color: Option<String>,
    pub border_width: Option<f32>,
    pub border_radius: f32,

    /// 是否显示内置「确定/取消」按钮（`show-buttons: false` 时内容区铺满，做成全自定义）
    pub show_buttons: bool,
    /// 是否显示并启用右上角 × 关闭按钮（`closable: false` 隐藏并禁用；遮罩/内置按钮关闭不受影响）
    pub closable: bool,
    /// 点击遮罩（对话框外部）是否关闭（`mask-closable: false` 时只能走 × / 内置按钮关闭）
    pub mask_closable: bool,
    /// 自定义内容子组件（在 Overlay 内渲染、事件下钻转发）
    pub content_children: Vec<DialogChild>,
    /// 内容区绝对矩形 (x, y, w, h)，用于命中裁剪与重排
    pub content_rect: (f32, f32, f32, f32),
    /// Overlay 源 id（事件打标签用，= Dialog 的 component.id）
    pub dialog_id: u64,
    /// 当前聚焦的内容子组件（Input/TextArea 打字/按键转发目标）
    focused_child: Option<WidgetPtr>,
    /// 内容子组件冒泡的语义事件（@click/@change/@input，供 registry 取出后派发）
    pending_events: Vec<Event>,
}

impl Dialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32, title: &str) -> Self {
        Self {
            name: String::new(),
            x, y, width, height,
            title: title.to_string(),
            content: String::new(),
            is_visible: false,
            is_modal: true,
            result: DialogResult::None,
            is_pressed: false,
            is_hovered: false,
            is_dragging: false,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            drag_start_dialog_x: 0.0,
            drag_start_dialog_y: 0.0,
            title_bar_height: 36.0,
            button_area_height: 50.0,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 4.0,
            show_buttons: true,
            closable: true,
            mask_closable: true,
            content_children: Vec::new(),
            content_rect: (0.0, 0.0, 0.0, 0.0),
            dialog_id: 0,
            focused_child: None,
            pending_events: Vec::new(),
        }
    }

    pub fn set_content(&mut self, content: &str) {
        self.content = content.to_string();
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.result = DialogResult::None;
        // 显示时按当前对话框原点重排内容子组件绝对坐标（首次布局或上次隐藏后坐标复位）
        self.position_children();
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
        self.is_dragging = false;
        // 关闭时清除内容子组件的输入焦点，避免残留在隐藏面板里
        self.clear_focus();
    }

    /// 处理鼠标点击，返回点击结果（Some=对话框关闭，None=保持显示）
    /// `render` 供内容子组件（Input/TextArea）按点击位置测量文本宽度以定位光标
    pub fn handle_mouse_click(&mut self, mx: f32, my: f32, render: &mut dyn Render) -> Option<DialogResult> {
        if !self.is_visible {
            return None;
        }

        self.is_pressed = true;

        // 检查关闭按钮区域（右上角 X，标题栏 chrome；`closable: false` 时禁用，放行给标题栏拖拽）
        let close_x = self.x + self.width - 30.0;
        let close_y = self.y + 5.0;
        if self.closable
            && mx >= close_x && mx <= close_x + 25.0 && my >= close_y && my <= close_y + 25.0
        {
            self.result = DialogResult::Close;
            self.hide();
            return Some(DialogResult::Close);
        }

        // 内置确定/取消按钮（仅 show_buttons 时命中；隐藏时该区域让位给内容）
        if self.show_buttons {
            let confirm_x = self.x + self.width - 160.0;
            let confirm_y = self.y + self.height - 45.0;
            if mx >= confirm_x && mx <= confirm_x + 70.0 && my >= confirm_y && my <= confirm_y + 30.0 {
                self.result = DialogResult::Confirm;
                self.hide();
                return Some(DialogResult::Confirm);
            }
            let cancel_x = self.x + self.width - 80.0;
            let cancel_y = self.y + self.height - 45.0;
            if mx >= cancel_x && mx <= cancel_x + 70.0 && my >= cancel_y && my <= cancel_y + 30.0 {
                self.result = DialogResult::Cancel;
                self.hide();
                return Some(DialogResult::Cancel);
            }
        }

        // 检查标题栏拖拽区域
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.title_bar_height {
            self.is_dragging = true;
            self.drag_start_x = mx;
            self.drag_start_y = my;
            self.drag_start_dialog_x = self.x;
            self.drag_start_dialog_y = self.y;
            return None; // 拖拽不返回结果
        }

        // 命中内容区子件：换算到子件绝对矩形，downcast 分发（镜像 ScrollView::handle_content_click）
        if self.hit_content_child(mx, my, render) {
            return None; // 内容交互不关闭对话框
        }

        // 模态对话框点击蒙版区域（对话框外部）关闭（`mask_closable: false` 时吞掉点击保持显示）
        if self.is_modal {
            if self.mask_closable
                && (mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height)
            {
                self.result = DialogResult::Close;
                self.hide();
                return Some(DialogResult::Close);
            }
            return None;
        }

        // 非模态对话框点击外部关闭（同受 mask_closable 管）
        if self.mask_closable
            && (mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height)
        {
            self.result = DialogResult::Close;
            self.hide();
            return Some(DialogResult::Close);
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
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if !input.is_disabled {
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
            }
            // TextArea：聚焦并开始拖拽选区
            if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if !textarea.is_readonly {
                    textarea.set_focused(true);
                    textarea.start_drag_selection(mx, my, render);
                    self.focused_child = Some(wp.clone());
                    return true;
                }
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
            if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                if slider.handle_mouse_click(mx, my) {
                    self.pending_events.push(
                        Event::new(EventType::Change, cid).with_value(slider.event_value()),
                    );
                    return true;
                }
            }
            // Label / Image 等：命中内容区但不产生交互（吞掉点击，防止误关闭）
            return true;
        }
        false
    }

    pub fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
        self.is_pressed = false;
        // 内容子组件的按下态复位（Button 按住高亮 / Input 选区拖拽 / Slider 拖拽）
        for dc in self.content_children.iter() {
            if let Ok(mut w) = dc.widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    btn.is_pressed = false;
                }
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_dragging {
                        input.end_drag_selection();
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_dragging {
                        textarea.end_drag_selection();
                    }
                }
            }
        }
    }

    /// 处理鼠标移动：更新 hover 与拖拽位移。返回 `moved` 表示对话框位置因拖拽发生变化
    /// （调用方据此重注册 Overlay 并让内容子组件随面板平移）。
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_visible {
            return false;
        }

        self.is_hovered = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;

        if self.is_dragging {
            let dx = mx - self.drag_start_x;
            let dy = my - self.drag_start_y;
            let nx = self.drag_start_dialog_x + dx;
            let ny = self.drag_start_dialog_y + dy;
            let moved = (nx - self.x).abs() > 0.5 || (ny - self.y).abs() > 0.5;
            self.x = nx;
            self.y = ny;
            // 面板移动后内容子组件绝对坐标随之重排
            self.position_children();
            return moved;
        }
        false
    }

    /// 创建 Overlay 条目（show 时调用）
    pub fn create_overlay_entry(&self, source_id: u64, window_width: f32, window_height: f32) -> OverlayEntry {
        // 模态对话框的 bounds 覆盖整个窗口，确保点击蒙版时也能命中
        let bounds = if self.is_modal {
            (0.0, 0.0, window_width, window_height)
        } else {
            (self.x, self.y, self.width, self.height)
        };

        // 克隆渲染所需数据
        let x = self.x;
        let y = self.y;
        let width = self.width;
        let height = self.height;
        let title = self.title.clone();
        let content = self.content.clone();
        let is_modal = self.is_modal;
        let title_bar_height = self.title_bar_height;
        let _button_area_height = self.button_area_height;
        let _is_hovered = self.is_hovered;
        let _is_dragging = self.is_dragging;
        let _border_radius = self.border_radius;
        // 面板背景/边框：支持纯色与渐变（渐变时边框改走一次描边）。
        let bg_opt = self.background_color.clone();
        let border_opt = self.border_color.clone();
        let bw_opt = self.border_width;
        // 是否绘制内置确定/取消按钮
        let show_buttons = self.show_buttons;
        // 是否绘制右上角 × 关闭按钮
        let closable = self.closable;
        // 自定义内容子组件：克隆其 WidgetPtr（Arc 廉价克隆），在 Overlay 内按绝对坐标自绘。
        // Widget: Send 且 WidgetPtr = Arc<Mutex<Box<dyn Widget>>> 可 Send → 允许捕获进闭包。
        // M29·G6：连 id 一起捕获——内层子件各自的 `opacity` 要独立生效，而 Overlay 渲染闭包
        // 拿不到主注册表，只能靠全局唯一真源按 id 取值（见 `render_child_in_alpha`）。
        let children: Vec<(u64, WidgetPtr)> = self.content_children.iter()
            .map(|dc| (dc.id, dc.widget.clone()))
            .collect();

        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let theme = crate::theme::get_theme();

            // 模态遮罩 - 使用渲染器的实际逻辑尺寸，确保覆盖整个窗口
            if is_modal {
                let (rw, rh) = render.get_logical_size();
                let mask_rect = Rectangle::new(0, 0, rw as i32, rh as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.dialog_mask_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, draw_attr)));
            }

            // 对话框主体
            let bg_style = bg_opt.clone().unwrap_or(ColorStyle::Color(theme.dialog_bg_color));
            let dialog_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, draw_attr)));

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

            // 内容文本
            let content_text = Text::new((x + 20.0) as i32, (y + title_bar_height + 15.0) as i32, content.clone())
                .with_font(Font::new(theme.font_family.clone(), 14.0));
            render.draw_shape(Shape::Text(ShapeAttr(content_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));

            // 确认按钮（仅 show_buttons）
            if show_buttons {
                let confirm_x = x + width - 160.0;
                let confirm_y = y + height - 45.0;
                let confirm_rect = Rectangle::new(confirm_x as i32, confirm_y as i32, 70, 30);
                render.draw_shape(Shape::Rectangle(ShapeAttr(confirm_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color))))));
                let confirm_text = Text::new((confirm_x + 10.0) as i32, (confirm_y + 7.0) as i32, "确定".to_string())
                    .with_font(Font::new(theme.font_family.clone(), 14.0));
                render.draw_shape(Shape::Text(ShapeAttr(confirm_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_primary_color))))));

                // 取消按钮
                let cancel_x = x + width - 80.0;
                let cancel_y = y + height - 45.0;
                let cancel_rect = Rectangle::new(cancel_x as i32, cancel_y as i32, 70, 30);
                render.draw_shape(Shape::Rectangle(ShapeAttr(cancel_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.button_bg_normal))))));
                let cancel_text = Text::new((cancel_x + 10.0) as i32, (cancel_y + 7.0) as i32, "取消".to_string())
                    .with_font(Font::new(theme.font_family.clone(), 14.0));
                render.draw_shape(Shape::Text(ShapeAttr(cancel_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.button_text_color))))));
            }

            // 自定义内容子组件：按绝对坐标在 Overlay 内自绘（子件已含自身 x/y，无需再偏移）。
            // 在遮罩/面板/按钮之后绘制，确保内容显示在半透明遮罩之上。
            for (cid, child) in &children {
                if let Ok(w) = child.lock() {
                    render_child_in_alpha(&**w, render, *cid);
                }
            }
        });

        // 点击检测回调
        let click_x = self.x;
        let click_y = self.y;
        let click_width = self.width;
        let click_height = self.height;
        let click_is_modal = self.is_modal;

        let click_fn: OverlayClickFn = Box::new(move |mx: f32, my: f32| -> bool {
            if click_is_modal {
                // 模态对话框：整个窗口都是点击区域（遮罩+对话框）
                true
            } else {
                // 非模态：只有对话框本身
                mx >= click_x && mx <= click_x + click_width && my >= click_y && my <= click_y + click_height
            }
        });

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
    /// Dialog 是浮层组件，其子节点不参与主布局引擎，故内容布局在此手动完成：
    /// - 单子为容器（VLayout/HLayout/Box）→ 直接作为内容模板铺满内容区；
    /// - 多子 → 隐式竖排（VLayout）。逐层递归算坐标，调 `create_widget` 生成子件实例，
    ///   记录相对对话框原点的 `base_x/base_y` + `@click` 处理器名 + tag。构建后立即定位。
    ///
    /// 参数由「子件切片」改为**宿主节点**：隐式竖排本身就是一个流式容器，它的
    /// `gravity`/`justify-content` 声明只写在宿主身上（M29·G1b）。若只传切片，
    /// 「`Dialog { Label; Label; gravity: center }`」这类声明会再次沦为静默无效——
    /// 正是 G1b 要消灭的缺陷类。单子容器那条路径不受影响，容器级声明仍取容器自己。
    pub fn build_content_children(&mut self, host: &Component, cx: f32, cy: f32, cw: f32, ch: f32) {
        let children = &host.children;
        self.content_rect = (cx, cy, cw, ch);
        self.content_children.clear();
        if children.is_empty() {
            return;
        }
        // 单子容器：以容器自身 space/padding 布局其子；多子：把整片视为隐式 VLayout
        if children.len() == 1 && Self::is_layout_container(&children[0].tag) {
            self.emit_subtree(&children[0], cx, cy, cw, ch, &mut Vec::new());
        } else {
            // 隐式竖排：space 默认 8，逐个子件按 VLayout 布局，容器级声明取宿主节点
            self.emit_vertical(host, children, cx, cy, cw, ch, 8.0, &mut Vec::new());
        }
        self.position_children();
    }

    /// 递归展开一棵子树：容器 → 布局其子；叶子 → create_widget 并登记 DialogChild。
    /// `_chain` 预留参数（当前未用于跨层继承底色，保持签名稳定）。
    fn emit_subtree(&mut self, c: &Component, x: f32, y: f32, w: f32, h: f32, _chain: &mut Vec<String>) {
        // hidden 子树：不创建/不递归（级联）。宿主 emit_* 放置循环已另行跳过其 offset 以保证不占位。
        if huiyu_gui_ui::tree::locate::is_hidden_component(c) {
            return;
        }
        let tag = c.tag.as_str();
        if tag == "VLayout" || tag == "Box" || tag == "BoxLayout" {
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            // 四边内边距与主布局引擎同源（此前只认 `padding` 简写，页面上写的
            // `padding-left/top/right/bottom` 在对话框内容里静默失效）。
            let (pl, pt, pr, pb) = layout_util::padding(c);
            self.emit_vertical(c, &c.children, x + pl, y + pt, (w - pl - pr).max(0.0), (h - pt - pb).max(0.0), space, _chain);
        } else if tag == "HLayout" {
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            let (pl, pt, pr, pb) = layout_util::padding(c);
            self.emit_horizontal(c, &c.children, x + pl, y + pt, (w - pl - pr).max(0.0), (h - pt - pb).max(0.0), space, _chain);
        } else if layout_util::is_stack_family(tag) {
            // M90 缺口 D（同族扩散面）：叠放族此前在本白名单里没有分支 ⇒ 一路掉到下面的叶子分支，
            // 只 `create_and_push` 出容器自身（背景/边框照画），页子件**一个都不建**。
            // 容器自身必须继续建出来（那是改造前唯一的可见物，砍掉会倒退），再按主引擎
            // `locate::calculate_box_layout` 的同一套叠放几何递归子件。未写高度的子件铺满内容盒
            // ——叠放语义下每页都占同一区域，与 [`Self::emit_horizontal`] 的叶子高度兜底一致。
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
    /// 主轴（垂直）消费 `justify-content`、交叉轴（水平）消费 `gravity`/`h-align`（M29·G1b），
    /// 取值与算式走主引擎同一出口（[`layout_util::justify`] / [`layout_util::h_shift`]）——
    /// 此前这里只做 space/weight/padding，子件恒贴内容框左上角，同一份声明写在顶层 VLayout
    /// 上却由 `locate.rs` 生效。缺省档（未声明时的 `(0, 0)` 与 `"left"`）逐字等于改造前行为：
    /// 未写宽度的子件本就撑满内容框，`h_shift` 无余量可移，恒返 0。
    fn emit_vertical(&mut self, container: &Component, kids: &[Component], x: f32, y: f32, w: f32, h: f32, space: f32, chain: &mut Vec<String>) {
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
        let mut placed = 0usize;
        for kid in &visible {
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
            placed += 1;
        }
    }

    /// 横排布局（HLayout 语义）：space + weight / match_parent 分宽，剩余宽度按 match_parent 平分
    ///
    /// 子件尺寸一律经 `layout_util::size_or`：显式像素 > `wrap_content` 内容测量（与主布局
    /// 引擎同源）> 兜底值。把 `wrap_content` 当成「没写宽度」落到 80/40，会让文字类子件
    /// （如内联文字 Switch）在对话框里被截断并与兄弟重叠。
    ///
    /// 主轴（水平）消费 `justify-content`、交叉轴（垂直）消费 `gravity`/`v-align`（M29·G1b），
    /// 口径与 [`Self::emit_vertical`] 对称；未声明时 `(0, 0)` + 贴行顶，逐像素不变。
    fn emit_horizontal(&mut self, container: &Component, kids: &[Component], x: f32, y: f32, w: f32, h: f32, space: f32, chain: &mut Vec<String>) {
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
        let mut placed = 0usize;
        for kid in &visible {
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
            placed += 1;
        }
    }

    /// 创建单个叶子子件并按对话框原点记录基准坐标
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
            let click_handler = match c.attributes.get("@click") {
                Some(AttrValue::String(s)) => Some(s.clone()),
                _ => None,
            };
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

    /// 把内容子组件按当前对话框原点重排到绝对坐标（show / 拖拽后 / resize 重建后调用）
    pub fn position_children(&mut self) {
        let ox = self.x;
        let oy = self.y;
        for dc in self.content_children.iter_mut() {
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

    /// 下钻设置内容子组件属性（{{}} 绑定推送到 Dialog 内部组件时经 registry 兜底调用）
    pub fn set_inner_widget_attr(&mut self, widget_id: u64, attr_name: &str, value: &str) -> bool {
        if let Some(dc) = self.content_children.iter_mut().find(|dc| dc.id == widget_id) {
            if let Ok(mut w) = dc.widget.lock() {
                w.set_attr(attr_name, value);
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
        // 提交旧聚焦 Input/TextArea 的失焦语义（@change 由 registry 侧不处理，保持简单：仅清 is_focused）
        for dc in self.content_children.iter() {
            if let Some(k) = keep {
                if std::sync::Arc::ptr_eq(&k, &dc.widget) {
                    continue;
                }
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
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused && !ta.is_readonly {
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
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused {
                    return ta.handle_key(key, mods);
                }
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
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused {
                    ta.set_ime_preedit(Some(text.to_string()));
                    return true;
                }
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
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused && !ta.is_readonly {
                    ta.commit_ime_text(text);
                    if cid != 0 {
                        self.pending_events.push(
                            Event::new(EventType::Input, cid).with_value(ta.text.clone()),
                        );
                    }
                    return true;
                }
            }
        }
        false
    }

    /// 当前持有文本焦点的内容子件（M34·H2）。
    ///
    /// 焦点态现在存于**子件自身**（registry 把子件临时主表化后走通用链置位），
    /// 旧的 `focused_child` 只在「作用域未生效 → 回退逐类型 downcast 分发」时才写，故优先尊重它、
    /// 否则按子件自述（[`crate::component::widget::widget_trait::ime_mode_of_widget`]）扫描。
    /// 光标闪烁 / 软键盘类型 / 输入判定都以此为源。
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
        if let Some(wp) = self.focused_child_ptr() {
            if let Ok(w) = wp.lock() {
                return crate::component::widget::widget_trait::ime_mode_of_widget(&**w);
            }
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
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused { return input.tick_cursor(); }
            }
            if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused { return ta.tick_cursor(); }
            }
        }
        false
    }

    // ---- 属性读取辅助（镜像 tab.rs / locate.rs 的 px/weight/match_parent 语义）----

    fn is_layout_container(tag: &str) -> bool {
        matches!(tag, "VLayout" | "HLayout" | "Box" | "BoxLayout")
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

impl Widget for Dialog {
    /// M41·R1：交出内容区全部子件，供运行期态快照/回注递归下钻。
    /// 对话框内的 Input/Select/DatePicker 不属主表，整树重建时它们的运行期态只能经本钩子被看到。
    fn child_widget_entries(&self) -> Vec<(u64, crate::component::widget::widget_trait::WidgetPtr)> {
        self.inner_widget_entries()
    }
    fn render(&self, _render: &mut dyn Render) {
        // Dialog 主体不渲染，全部通过 Overlay 层渲染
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

    /// M33·K2 交出内容区命中可聚焦白名单的子件 id（供模态焦点域 `scope_ids`）：按内容子件**树序**，
    /// 命中 [`focus_util::is_focusable_tag`] 者入列；子件再套容器时下钻其 `focusable_inner_ids`——
    /// 浮层内部件**不进主注册表**，K1 的 `collect_focus_chain` 收不到，只能经本钩子交出（判据 1 封闭作用域来源）。
    fn focusable_inner_ids(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = Vec::new();
        for dc in self.content_children.iter() {
            if crate::component::widget::focus_util::is_focusable_tag(&dc.tag) {
                ids.push(dc.id);
            }
            if let Ok(cw) = dc.widget.lock() {
                ids.extend(cw.focusable_inner_ids());
            }
        }
        ids
    }
    /// M34·H2 交出内容子件（供 registry 在一次事件派发内将其**临时主表化**）：
    /// 宿主不感知子件类型，registry 拿到子件后走那条已给 35+ 组件条了分支的通用链，
    /// 因而对话框内不再需要逐类型 downcast 转发（子件自己的下拉/日期浮层也自动能用）。
    fn host_content_children(&self) -> Vec<(u64, WidgetPtr)> {
        self.content_children.iter().map(|dc| (dc.id, dc.widget.clone())).collect()
    }

    /// 命中口径与 [`Self::hit_content_child`] 逐字一致：子件坐标已是窗口绝对坐标
    ///（= 面板原点 + `base_x/base_y`），无需再加宿主偏移。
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

    /// 面板矩形（不含遮罩）：滚轮/悬停据此判定是否进入作用域。
    /// 非模态 Dialog 的 Overlay bounds 本就是面板矩形，口径同此。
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

    /// M15·C0：按 id 取内容子组件，供拖拽总线寻址 Dialog 内声明了 `draggable`/`drop-target`
    /// 的组件（子件由本宿主创建并持有、不进主注册表）。子件直接落在窗口坐标，折算量 `(0,0)`。
    fn dnd_inner_find(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        if let Some(dc) = self.content_children.iter().find(|dc| dc.id == id) {
            return Some((dc.widget.clone(), (0.0, 0.0)));
        }
        for dc in self.content_children.iter() {
            if let Ok(cw) = dc.widget.lock() {
                if let Some(found) = cw.dnd_inner_find(id) {
                    return Some(found);
                }
            }
        }
        None
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        None // Dialog uses custom click handling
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

    /// 可见对话框：400×300 位于原点。
    fn visible_dialog() -> Dialog {
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "提示");
        d.show();
        d
    }

    /// × 关闭按钮命中中心：close_x = x+width-30, close_y = y+5, 25×25
    fn close_hit() -> (f32, f32) {
        (400.0 - 30.0 + 12.0, 5.0 + 12.0)
    }

    /// 默认可关：× 与点遮罩两条路径都关闭（钉住两个开关的默认值，防回归）。
    #[test]
    fn default_close_paths_work() {
        let mut r = NoopRender;
        let mut d = visible_dialog();
        let (cx, cy) = close_hit();
        assert_eq!(d.handle_mouse_click(cx, cy, &mut r), Some(DialogResult::Close), "默认点 × 应关闭");
        assert!(!d.is_visible);

        let mut d = visible_dialog();
        assert_eq!(
            d.handle_mouse_click(-10.0, 150.0, &mut r),
            Some(DialogResult::Close),
            "默认点遮罩（面板外）应关闭"
        );
        assert!(!d.is_visible);
    }

    /// `closable: false`：× 区点击被禁用（放行给标题栏拖拽），对话框保持显示。
    #[test]
    fn closable_false_blocks_close_button_click() {
        let mut d = visible_dialog();
        d.closable = false;
        let mut r = NoopRender;
        let (cx, cy) = close_hit();
        assert!(d.handle_mouse_click(cx, cy, &mut r).is_none(), "closable=false 点 × 不应关闭");
        assert!(d.is_visible, "点击 × 区后对话框应保持显示");
        assert!(d.is_dragging, "× 区放行后应落入标题栏拖拽分支");
    }

    /// `mask_closable: false`：点遮罩不再关闭，但 × 关闭路径不受影响。
    #[test]
    fn mask_closable_false_blocks_outside_click_but_x_still_closes() {
        let mut d = visible_dialog();
        d.mask_closable = false;
        let mut r = NoopRender;
        assert!(
            d.handle_mouse_click(-10.0, 150.0, &mut r).is_none(),
            "mask_closable=false 点遮罩不应关闭"
        );
        assert!(d.is_visible, "点遮罩后对话框应保持显示");
        let (cx, cy) = close_hit();
        assert_eq!(
            d.handle_mouse_click(cx, cy, &mut r),
            Some(DialogResult::Close),
            "× 关闭不应受 mask_closable 影响"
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

        let mut hidden = label(602, 24.0);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut v = Component::new("VLayout".to_string());
        v.id = 900;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(label(601, 20.0));
        v.children.push(hidden);
        v.children.push(label(603, 30.0));

        // 内容区 (20,46,360,200)：单子容器按自身 space/padding 铺进内容区
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        let mut host = Component::new("Dialog".to_string());
        host.children.push(v);
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);

        let rect = |id: u64| {
            let w = d.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        assert_eq!(rect(601), (30.0, 52.0, 346.0, 20.0), "内容框 = 内容区 - 四边 padding");
        assert_eq!(rect(603).1, 84.0, "52 + 20 + space(12)：hidden 不占位也不占 gap");
        assert!(d.find_widget_by_id(602).is_none(), "hidden 子件不应建件");
    }

    /// `weight: 1` 子件在对话框内容区也吃掉余高：声明里的 `height: 0` 只是占位写法，
    /// 不能反过来把父级分到的份额压成 0（与主布局 / Tab 页模板 / Splitter 面板同口径）。
    #[test]
    fn content_honors_weight_children() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }

        let mut fixed = Component::new("Label".to_string());
        fixed.id = 611;
        fixed.attributes.insert("height".to_string(), px(20.0));

        let mut grown = Component::new("Label".to_string());
        grown.id = 612;
        grown.attributes.insert("height".to_string(), px(0.0));
        // `weight: 1` 在 tokenizer 里走专门分支，落成 AttrValue::Weight（不是 Number）。
        grown.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut v = Component::new("VLayout".to_string());
        v.id = 901;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(fixed);
        v.children.push(grown);

        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        let mut host = Component::new("Dialog".to_string());
        host.children.push(v);
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);

        let w = d.find_widget_by_id(612).expect("weight 子件应已建件");
        let w = w.lock().unwrap();
        let (x, y) = w.get_position();
        let (sw, sh) = w.get_size();
        // 内容框 186 高：186 − 固定 20 − gap 12 = 154 全给 weight 子件
        assert_eq!((x, y, sw, sh), (30.0, 84.0, 346.0, 154.0), "weight 子件应吃满余高");
    }

    /// M29·G1b 金标·Dialog：多子**隐式竖排**时容器级 `gravity` 只能写在宿主节点上——
    /// `build_content_children` 曾只收子件切片，`Dialog { Label; Label; gravity: center }`
    /// 这类声明无处可取，正是本项要消灭的「在顶层生效、在容器里静默无效」缺陷类。
    /// 单子容器那条路径一并验（对齐取容器自身声明），并各配零回归断言。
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

        // 隐式竖排：宿主声明 gravity: center ⇒ x = 20 + (360-100)/2 = 150
        let mut host = Component::new("Dialog".to_string());
        host.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        host.children.push(narrow(701));
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);
        let w = d.find_widget_by_id(701).expect("隐式竖排子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 150.0, "宿主 gravity: center 应把 100px 子件水平居中");

        // 单子容器：容器级声明取 VLayout 自身 ⇒ 20 + padding-left 10 + (346-100)/2 = 153
        let mut v = Component::new("VLayout".to_string());
        v.id = 902;
        v.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.children.push(narrow(703));
        let mut container_host = Component::new("Dialog".to_string());
        container_host.children.push(v);
        let mut d2 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d2.build_content_children(&container_host, 20.0, 46.0, 360.0, 200.0);
        let w = d2.find_widget_by_id(703).expect("容器内子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 153.0, "对齐声明取容器自身，padding 先收缩内容框");

        // 零回归：宿主与子件都不声明 ⇒ 贴内容框左缘，逐像素等于改造前。
        let mut bare = Component::new("Dialog".to_string());
        bare.children.push(narrow(702));
        let mut d3 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d3.build_content_children(&bare, 20.0, 46.0, 360.0, 200.0);
        let w = d3.find_widget_by_id(702).expect("未声明对齐的子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 20.0);
    }
}
