use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
use huiyu_gui_ui::tree::locate::{effective_h_align, effective_v_align, LayoutResult};
use crate::event::{EventType, Event};
use crate::component::widget::common::MessageType;

pub type ClickCallback = Box<dyn FnMut() + Send>;

/// Overlay 层渲染回调类型
/// 接收 &mut dyn Render，在所有普通组件渲染完成后调用
pub type OverlayRenderFn = Box<dyn Fn(&mut dyn Render) + Send>;

/// Overlay 层点击检测回调类型
/// 接收鼠标坐标 (x, y)，返回 true 表示点击命中了 Overlay 内容
pub type OverlayClickFn = Box<dyn Fn(f32, f32) -> bool + Send>;

/// Overlay 层条目
///
/// 弹框/下拉等需要覆盖兄弟节点的内容注册为 Overlay 条目，
/// 在所有普通组件渲染完成后统一渲染，保证始终在最上层。
pub struct OverlayEntry {
    /// 关联的源组件 ID（用于注销时匹配）
    pub source_id: u64,
    /// 渲染回调
    pub render_fn: OverlayRenderFn,
    /// 点击检测回调
    pub click_fn: OverlayClickFn,
    /// Overlay 区域的边界（用于脏渲染时判断重叠）
    pub bounds: (f32, f32, f32, f32), // (x, y, width, height)
}

/// **装饰型 Overlay 的边界判定**：`bounds` 宽或高 ≤ 0 的条目视为「只画不拦」的装饰层。
///
/// 用途：应用侧需要在最上层画一块**没有交互区域**的图形（设计器的选中框与 8 向把手）时，
/// 既想要 Overlay 的「永远盖在兄弟节点之上、且不参与预览渲染主路径」，又不能像弹层那样吞掉
/// 基础层输入。普通 Overlay 有两处拦截——`click_in_overlay_bounds`（bounds 内的点击不传播）与
/// `has_blocking_overlay`（mousemove 清除基础层 hover 并早退，连带 mousedrag 不再派发），
/// 零面积 bounds 让前者天然落空，本判定让后者与「Tooltip 悬停穿透」同等处理。
pub fn is_decorative_overlay_bounds(bounds: (f32, f32, f32, f32)) -> bool {
    bounds.2 <= 0.0 || bounds.3 <= 0.0
}

/// M15 拖拽幽灵影像（Ghost）：拖拽进行中跟随光标、以半透明矩形 + 行文本预览被拖起项。
/// 仅在 `DragCoordinator` 处于 Active 时由 [`WidgetRegistry::render_overlays`] 绘制。
pub struct DragGhost {
    /// 幽灵宽（取源行矩形宽）
    pub w: f32,
    /// 幽灵高（取源行矩形高）
    pub h: f32,
    /// 预览文本（行显示值）
    pub label: String,
    /// 当前光标窗口坐标（幽灵左上角从此偏移）
    pub cursor: (f32, f32),
}

impl DragGhost {
    /// 在 Overlay 层绘制幽灵：半透明圆角底 + 主色左边条 + 文本。
    pub fn render(&self, render: &mut dyn Render) {
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::basic_shape::text::Text;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color::Color;
        use huiyu_gui_ui::style::color_style::ColorStyle;
        use huiyu_gui_ui::style::font::Font;

        let theme = crate::theme::get_theme();
        // 光标右下偏移一点，避免被指针盖住；宽取行宽但封顶不超窗口。
        let gx = (self.cursor.0 + 12.0).min(self.window_width_clamp(render));
        let gy = self.cursor.1 + 12.0;
        let gw = self.w.min(240.0).max(60.0);
        let gh = self.h.max(18.0).min(48.0);

        // 半透明底（主题 surface 色 + alpha）
        let bg = Color::rgba(theme.surface_color.red, theme.surface_color.green, theme.surface_color.blue, 200);
        let bg_rect = Rectangle::new(gx as i32, gy as i32, gw as i32, gh as i32);
        let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_attr)));

        // 主色左边条
        let strip = Color::rgba(theme.primary_color.red, theme.primary_color.green, theme.primary_color.blue, 220);
        let strip_rect = Rectangle::new(gx as i32, gy as i32, 4, gh as i32);
        let strip_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(strip)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(strip_rect, strip_attr)));

        // 预览文本
        if !self.label.is_empty() {
            let ts = 13.0;
            let ty = gy + (gh - ts) / 2.0;
            let txt = Text::new((gx + 10.0) as i32, ty as i32, self.label.clone())
                .with_font(Font::new(theme.font_family.clone(), ts));
            let fg = Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 230);
            let tattr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg)));
            render.draw_shape(Shape::Text(ShapeAttr(txt, tattr)));
        }
    }

    /// 幽灵绘制时用于夹取右界的窗口宽（从 render 侧无直接访问，取一个足够大的软上限）。
    fn window_width_clamp(&self, _render: &mut dyn Render) -> f32 {
        f32::MAX / 2.0
    }
}

/// 独立的通知 Overlay（不依赖 UI 声明的 Notification widget）
/// 通过 App::notification() 全局 API 触发
pub struct NotificationOverlay {
    /// 唯一 ID
    pub id: u64,
    /// 通知标题
    pub title: String,
    /// 通知内容
    pub message: String,
    /// 消息类型
    pub message_type: MessageType,
    /// 显示时间戳
    pub show_time: crate::common::time_compat::Instant,
    /// 自动关闭延迟（毫秒）
    pub duration_ms: u64,
    /// 淡出进度（0.0=完全可见，1.0=完全透明）
    pub fade_out_progress: f32,
    /// 是否正在淡出
    pub is_fading_out: bool,
    /// 淡出动画持续时间（毫秒）
    pub fade_out_duration_ms: u64,
    /// 通知位置
    pub position: crate::component::widget::notification::NotificationPosition,
    /// 通知宽度
    pub width: f32,
    /// 通知高度
    pub height: f32,
    /// 通知距离窗口边缘的间距
    pub margin: f32,
}

impl NotificationOverlay {
    /// 获取当前透明度
    pub fn get_opacity(&self) -> f32 {
        1.0 - self.fade_out_progress
    }

    /// 开始淡出动画
    pub fn start_fade_out(&mut self) {
        self.is_fading_out = true;
        self.fade_out_progress = 0.0;
    }

    /// 更新通知状态，返回 true 表示通知已完全消失
    pub fn update(&mut self) -> bool {
        // 到时间直接消失，不做淡出动画
        if self.duration_ms > 0 {
            if crate::common::time_compat::Instant::now() >= self.show_time + std::time::Duration::from_millis(self.duration_ms) {
                return true;
            }
        }

        false
    }

    /// 根据位置和窗口尺寸计算通知的实际显示坐标
    pub fn get_display_position(&self, window_width: f32, window_height: f32) -> (f32, f32) {
        use crate::component::widget::notification::NotificationPosition;
        let margin = self.margin;
        match self.position {
            NotificationPosition::TopRight => {
                (window_width - self.width - margin, margin)
            }
            NotificationPosition::BottomRight => {
                (window_width - self.width - margin, window_height - self.height - margin)
            }
            NotificationPosition::TopLeft => {
                (margin, margin)
            }
            NotificationPosition::BottomLeft => {
                (margin, window_height - self.height - margin)
            }
            NotificationPosition::TopCenter => {
                ((window_width - self.width) / 2.0, margin)
            }
            NotificationPosition::BottomCenter => {
                ((window_width - self.width) / 2.0, window_height - self.height - margin)
            }
        }
    }

    /// 渲染通知
    pub fn render(&self, render: &mut dyn Render, window_width: f32, window_height: f32) {
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::basic_shape::text::Text;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color::Color;
        use huiyu_gui_ui::style::color_style::ColorStyle;
        use huiyu_gui_ui::style::font::Font;

        let (x, y) = self.get_display_position(window_width, window_height);
        let alpha = (self.get_opacity() * 255.0) as u8;
        let width = self.width;
        let height = self.height;

        // 获取消息类型对应的主题色
        let theme_color = match self.message_type {
            MessageType::Info => Color::rgb(100, 150, 250),
            MessageType::Warning => Color::rgb(250, 173, 20),
            MessageType::Error => Color::rgb(245, 63, 63),
            MessageType::Success => Color::rgb(82, 196, 26),
        };

        // 绘制背景（浅灰色）
        let bg_color = Color::rgba(242, 242, 242, alpha);
        let bg_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        // 绘制左侧主题色条
        let strip_color = Color::rgba(theme_color.red, theme_color.green, theme_color.blue, alpha);
        let strip_rect = Rectangle::new(x as i32, y as i32, 4, height as i32);
        let strip_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(strip_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(strip_rect, strip_draw_attr)));

        // 绘制边框
        let border_color = Color::rgba(220, 220, 220, alpha);
        let border_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
        let border_width = 1;
        let top = Rectangle::new(x as i32, y as i32, width as i32, border_width);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
        let bottom = Rectangle::new(x as i32, (y + height - 1.0) as i32, width as i32, border_width);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
        let left = Rectangle::new(x as i32, y as i32, border_width, height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
        let right = Rectangle::new((x + width - 1.0) as i32, y as i32, border_width, height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        // 绘制图标（字号/垂直居中方式与 Button 文字保持一致）
        let icon = match self.message_type {
            MessageType::Info => "i",
            MessageType::Warning => "!",
            MessageType::Error => "x",
            MessageType::Success => "ok",
        };
        let icon_font_size = 14.0;
        let icon_color = Color::rgba(theme_color.red, theme_color.green, theme_color.blue, alpha);
        let icon_text = Text::new((x + 14.0) as i32, (y + (height - icon_font_size) / 2.0) as i32, icon.to_string())
            .with_font(Font::new(crate::theme::get_theme().font_family.clone(), icon_font_size));
        let icon_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(icon_color)));
        render.draw_shape(Shape::Text(ShapeAttr(icon_text, icon_draw_attr)));

        // 绘制标题
        if !self.title.is_empty() {
            let title_color = Color::rgba(48, 49, 51, alpha);
            let title_text = Text::new((x + 36.0) as i32, (y + 18.0) as i32, self.title.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let title_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(title_color)));
            render.draw_shape(Shape::Text(ShapeAttr(title_text, title_draw_attr)));
        }

        // 绘制消息内容
        if !self.message.is_empty() {
            let msg_color = Color::rgba(96, 98, 102, alpha);
            let msg_y = if self.title.is_empty() {
                y + (height - 12.0) / 2.0
            } else {
                y + 36.0
            };
            let msg_text = Text::new((x + 36.0) as i32, msg_y as i32, self.message.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let msg_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(msg_color)));
            render.draw_shape(Shape::Text(ShapeAttr(msg_text, msg_draw_attr)));
        }

        // 绘制关闭按钮
        let close_color = Color::rgba(96, 98, 102, alpha);
        let close_text = Text::new(
            (x + width - 20.0) as i32,
            (y + (height - 12.0) / 2.0) as i32,
            "x".to_string(),
        ).with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
        let close_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(close_color)));
        render.draw_shape(Shape::Text(ShapeAttr(close_text, close_draw_attr)));
    }
}

pub trait Widget: Send {
    fn render(&self, render: &mut dyn Render);
    /// 是否为 ScrollView 容器。嵌套渲染时用于决定裁剪/重绘策略：父 ScrollView 在
    /// 「条带重绘」场景下对 ScrollView 子组件改用完整内容区裁剪，避免内层只重绘条带
    /// 而沿用父平移的旧像素导致错位。默认 false。
    fn is_scroll_view(&self) -> bool { false }
    fn set_position(&mut self, x: f32, y: f32);
    fn set_size(&mut self, width: f32, height: f32);
    fn get_position(&self) -> (f32, f32);
    fn get_size(&self) -> (f32, f32);
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> { None }

    /// M10：设置组件旋转角度（度），用于路径动画/路径布局的朝向跟随。
    /// 默认 no-op，需要旋转支持的组件覆写本方法。
    fn set_rotation(&mut self, _deg: f32) {}
    /// M10：获取组件旋转角度（度），默认 0。
    fn get_rotation(&self) -> f32 { 0.0 }

    /// 是否为「可交互」组件：需要被 ScrollView / Tab 等容器命中并接收转发的鼠标事件
    /// （点击 / 拖拽 / 悬停 / 滚轮）。默认 false——纯展示组件（Label / Image / Divider /
    /// 容器 / 布局）不参与命中，避免其矩形抢占与之重叠的子组件点击。
    ///
    /// 设计意图：把「是否可交互」下沉为组件自身的能力声明，容器据此自动纳入命中集合，
    /// 新增可交互组件只需覆写本方法，无需在容器侧维护组件类型白名单/黑名单。
    fn is_interactive(&self) -> bool { false }

    /// DSL 字符串 `id`（`id: "xxx"`）访问器。
    ///
    /// **按 id 命令式寻址已与本方法解耦**：主注册表组件经 `WidgetRegistry` 的 `dsl_index`
    /// 寻址（构建期按 `id:` 属性登记，与类型无关，见 [`WidgetRegistry::register_dsl_id`]），
    /// 宿主内部件经 [`Widget::inner_dsl_entries`] 交出明细后同样按 id 命中——两者都不读
    /// `dsl_id()`。故**新组件无需覆写本方法**即可被 `with_widget_by_id` 寻址；保留它只为
    /// 「组件自身持有 `id: String` 字段」的类型，以及仍在按 `dsl_id()` 自比对的旧调用点。
    /// 默认 `""`：不影响任何寻址。
    fn dsl_id(&self) -> &str { "" }
    /// DSL 字符串 `id` 写入器：`create_widget` 拿到 `Some(WidgetPtr)` 后统一回填，
    /// 无需在每个 tag 分支手写 `widget.id = id`。默认 no-op，与 `dsl_id` 成对覆写。
    fn set_dsl_id(&mut self, _id: &str) {}

    /// 宿主自持的**内部件 id 明细**：返回 `(DSL id, 内部件)` 列表，供
    /// [`WidgetRegistry::with_widget_by_id`] 在内部件上按 id 命中。
    ///
    /// 为什么需要它：ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog、Drawer、
    /// FloatLayout 内容区的子件由宿主内部创建并持有，**不进主注册表**，且建件发生在宿主
    /// 内部方法里、拿不到 registry，因此无法写进 `dsl_index`；改由容器自持「DSL id → 子件」
    /// 明细、经本方法统一交出，注册表按 id 逐容器询问。
    ///
    /// 明细里的 id 取自模板的 `id:` 属性（[`component_dsl_id`]），与内部件是否覆写
    /// [`Widget::dsl_id`] 无关——**任何 tag 只要写了 `id:` 即可命中**。
    /// 顺序即命中优先级（同 id 多份时取先出现者），实现应保证**当前可见内容优先**。
    /// 默认空表（非容器组件）。
    fn inner_dsl_entries(&self) -> Vec<(String, WidgetPtr)> { Vec::new() }

    /// M33·K2 宿主自持的**可聚焦内部件 id** 列表：供模态焦点域（Dialog/Drawer/FloatLayout）构建 `scope_ids`。
    ///
    /// 这些内部件（对话框/抽屉内的 Input/Button/…）由宿主创建并持有、**不进主注册表**，故 K1 的
    /// [`collect_focus_chain`] 按主表 `is_built` 过滤后收不到它们。宿主据自身内容子件的 tag 是否命中
    /// [`focus_util::is_focusable_tag`] 交出这些 id（顺序即 Tab 遍历序）。默认空表（非浮层宿主、或浮层无聚焦子件）。
    fn focusable_inner_ids(&self) -> Vec<u64> {
        Vec::new()
    }

    // ===== M41·R1 运行期态自述（整树重建回注的唯一入口）=====
    //
    // 为什么要有这三个钩子：整树重建（resize / 最大化还原 / 热重载 / 任何走到
    // `build_widgets_for_view_sync` 的属性变更）会 `clear()` 掉全部实例、按 DSL 重烘一件全新的，
    // 于是「只活在当前实例里、既非模型字段也非 DSL 静态初值」的运行期态必须显式搬运。此前这件事
    // 由工厂里十几对**手写**快照/回注完成（`get_all_*` + `restore_*`），每加一个有状态的组件就要
    // 去工厂里加一对，漏加即「一点就弹回初值」（本次报的 `active-group` 高亮、以及 Splitter 折叠、
    // Collapse 展开、DatePicker 选值、Table 排序/勾选都是同一成因）。并且各对快照各自维护一份
    // 「下钻哪几种容器」的白名单，嵌套覆盖极不一致（`get_all_stacked_selections` 只扫顶层 ⇒
    // 嵌在 Splitter 面板里的 Tab 选中页必丢）。
    // 改为**组件自述 + 一条通用递归**：新增容器只需覆写 `child_widget_entries`，
    // 新增有状态组件只需覆写一对 snapshot/restore，工厂侧零改动。

    /// 宿主自持的**全部内部子件** `(widget id, 指针)`，供 [`WidgetRegistry::collect_runtime_states`]
    /// 递归下钻。与 [`inner_dsl_entries`](Widget::inner_dsl_entries)（按 DSL 字符串 id 寻址）、
    /// [`host_content_children`](Widget::host_content_children)（仅浮层事件派发用）是三套不同口径，
    /// 本方法要求**无条件**交出宿主持有的全部子件（含不可见的页/面板）。
    /// 默认空表（非容器组件）。
    fn child_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
        Vec::new()
    }

    /// M51·H11（advice §17）按**数值 component id** 取宿主内部子件：数据/选项回灌的统一寻址口。
    ///
    /// 为什么不直接用 [`child_widget_entries`](Widget::child_widget_entries) 线性查：本方法允许宿主
    /// 保留**自己的命中优先级**。TabControl 是唯一需要覆写的容器——它的
    /// [`inner_widget_entries`](crate::component::widget::tab::TabControl::inner_widget_entries) 按
    /// **页序**交出各页子件（第 0 页在前），而同模板多页实例化时不同页的子件共享同一 component id，
    /// 线性查会命中**隐藏页**；只有 [`find_widget_by_id`](crate::component::widget::tab::TabControl::find_widget_by_id)
    /// 才带「当前可见页优先 + 缓存未建先补建」语义（与 M15·C2 的 DSL id 通道同口径）。
    /// 其余容器（ScrollView / Splitter / Dialog / Drawer / FloatLayout）的 `find_widget_by_id`
    /// 与本默认实现等价，无需覆写；嵌套由 [`WidgetRegistry::locate_inner_widget`] 的全递归兜底。
    /// 默认：在自述子件里取首个同 id 者（非容器返回 `None`）。
    fn inner_widget_by_numeric_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        self.child_widget_entries()
            .into_iter()
            .find(|(cid, _)| *cid == widget_id)
            .map(|(_, w)| w)
    }

    /// 交出本件的**运行期态快照**，整树重建后原样送回同 id 的新实例。
    ///
    /// 返回 `None` = 本件无需要搬运的态（绝大多数组件、以及所有纯展示件），默认即此。
    /// 载荷是组件自定义的小结构体（[`RuntimeState`] 做类型擦除），downcast 由
    /// [`restore_runtime_state`](Widget::restore_runtime_state) 自己负责，故字段类型不受
    /// 「绑定宏类型白名单」限制（`HashSet`/`Vec`/元组都能带）。
    ///
    /// `bound_attrs`：本件在 DSL 里声明了 `{{}}` 绑定的**目标属性名**清单。判据必须用它：
    /// 绑定重放发生在回注**之前**，凡已有绑定通道的态（如 `Input.text`、`Pagination.current`）
    /// 归模型所有，若再塞进快照，回注就会拿重建前的旧值盖掉模型刚推下来的新值（**新引入的回归**）。
    /// 故实现只在「该属性名不在 `bound_attrs` 里」时才认领对应的态。
    fn runtime_state_snapshot(&self, _bound_attrs: &[String]) -> Option<RuntimeState> {
        None
    }

    /// 把 [`runtime_state_snapshot`](Widget::runtime_state_snapshot) 交出的载荷回注到本（全新）实例。
    ///
    /// 实现须自行 downcast，**类型不符时静默忽略**：热重载可能把某处换成了别的 tag，
    /// 此时旧载荷与新实例无关，报 panic 或强行套用都比重置为 DSL 初值更糟。
    /// 尺寸/条数变化按「取交集、越界钳制」处理（与 `Splitter::set_boundaries` 同口径）。
    /// 默认 no-op（无态可搬的组件无需覆写）。
    fn restore_runtime_state(&mut self, _state: RuntimeState) {}

    // ===== M34·H1 浮层宿主「内容子件临时主表化」钩子（仅 Dialog / Drawer 覆写）=====
    //
    // 为什么需要这三个钩子：Dialog/Drawer 的内容子件由宿主创建并持有、**不进主注册表**，
    // 于是 `handle_mouse_click` 等通用分发链（覆盖 35+ 组件的那一条）完全够不到它们，
    // 宿主只能自己写一份 downcast 白名单（此前 Drawer 只认 7 类组件，其余静默失效，
    // 且滚轮/拖拽/悬停/双击/嵌套浮层一律不进内容区）。
    // 注册表改为：一次事件派发期间把本宿主的内容子件**临时换入** `widgets`（见
    // [`WidgetRegistry::begin_host_scope`]），通用链零改动即可服务所有组件；派发结束换回。
    // 三个钩子就是这条机制所需的全部宿主信息——**宿主自述、类型无关**，新增浮层宿主
    // 只需覆写这三个方法，无需再写第四份分发代码。

    /// 内容区的**全部**子件明细 `(widget id, 指针)`（顺序即命中优先级，越靠前越优先）。
    ///
    /// 前提：子件的 `get_position()` 已是**窗口绝对坐标**（宿主 `position_children` 已把
    /// 面板原点叠加进 base_x/base_y），否则换进主表后通用链的矩形命中会整体偏移。
    /// 默认空表（非浮层宿主、或浮层无内容子件）。
    fn host_content_children(&self) -> Vec<(u64, WidgetPtr)> {
        Vec::new()
    }

    /// 按下/双击命中判定：`(x,y)` 是否落在本**可见**宿主的某个内容子件矩形内。
    /// 为真时注册表才进入子件作用域（面板留白 / 标题栏 / ✕ / 遮罩仍走宿主自身的 chrome 链）。
    /// 默认 `false`。
    fn host_content_hit(&self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 几何包含判定：`(x,y)` 是否落在本**可见**宿主的面板矩形内（含标题栏与留白，不含遮罩）。
    /// 供滚轮与悬停这类「没有具体子件目标、但只要光标在面板内就该派发给子件」的事件使用。
    /// 默认 `false`。
    fn host_panel_contains(&self, _x: f32, _y: f32) -> bool {
        false
    }

    // ===== M15 A3 拖拽（DnD）行级能力协议（默认不参与，List/Tree/Table/Tab 覆写）=====

    /// 命中窗口坐标 `(x,y)` 处的**可拖拽行/项**：返回 `(行索引, 显示文本, 该行屏幕矩形)`。
    /// 默认 `None`——整块作为单一拖拽源（无行级概念）。List/Tree/Table/Tab 覆写后，
    /// 注册表总线据此用 `on_press_with_item` 携带行索引/文本，并按矩形绘制幽灵影像。
    fn hit_drag_item(&self, _x: f32, _y: f32) -> Option<(usize, String, (f32, f32, f32, f32))> {
        None
    }

    /// 取第 `index` 行的**完整数据**（类型擦除），供 `@drop` 回调 downcast 回原结构体。
    /// 默认 `None`。List/Tree/Table 等持有 `Vec<Box<dyn ListItemData>>` 的组件覆写。
    fn drag_item_any(&self, _index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        None
    }

    /// 作为**放置落点**：给定窗口坐标 `(x,y)` 返回插入行索引（`0..=count`）。
    /// 默认 `None`——落点无行级插入位（整块接收）。覆写后 `@dragover`/`@drop` 的
    /// `item_index` 携带该插入位，供回调与插入指示线使用。
    fn drop_index_at(&self, _x: f32, _y: f32) -> Option<usize> {
        None
    }

    /// 拖拽悬停本组件**边缘**时步进自动滚动（边缘自动滚动，tick/移动驱动）：
    /// 传入当前光标窗口坐标，命中上/下（或左/右）边缘带时滚动一小步，返回是否发生变化（需重绘）。
    /// 默认 `false`。List/Tree/Table/ScrollView 等可滚动组件覆写。
    fn drag_edge_scroll(&mut self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 作为**放置落点**时第 `index` 插入位对应的**插入指示线矩形**（组件自身坐标系 `(x,y,w,h)`，
    /// 通常为一条薄横带）。默认 `None`（无行级插入线）。List/Tree/Table/Tab 覆写后由注册表
    /// 换算到屏幕坐标在 Overlay 层绘线。命中 drilled 内部子件时，注册表按 [`drag_inner_hit`] 返回
    /// 的偏移把该矩形平移回屏幕坐标。
    fn drag_insert_rect(&self, _index: usize) -> Option<(f32, f32, f32, f32)> {
        None
    }

    /// 是否含**内部可拖拽/落点子件**、需注册表下钻命中的容器（ScrollView/Tab）。
    /// 默认 `false`。覆写后容器经 [`drag_inner_hit`](Widget::drag_inner_hit) 交出命中的内部子件。
    fn has_drag_inner(&self) -> bool {
        false
    }

    /// 下钻：容器把落在窗口绝对坐标 `(x,y)` 的**内部子件**中命中且面积最小者交出，返回
    /// `(子件 id, 该子件, (dx, dy))`。内部子件持久位置处于**内容空间**（含容器原点、不含滚动），
    /// 注册表须以 `(x + dx, y + dy)` 喂给该子件的 `hit_drag_item`/`drop_index_at`/`drag_edge_scroll`
    /// 才能正确命中（ScrollView 的 `dx=scroll_offset_x, dy=scroll_offset`，Tab 的 `dx=0, dy=scroll_offset`）。
    /// 默认 `None`（无内部下钻）。ScrollView/TabControl 覆写遍历其缓存子件。
    fn drag_inner_hit(&self, _x: f32, _y: f32) -> Option<(u64, std::sync::Arc<std::sync::Mutex<Box<dyn Widget>>>, (f32, f32))> {
        None
    }

    /// M15·C0 下钻**按 id** 取内部子件：返回 `(该子件, (dx, dy))`，折算约定与
    /// [`drag_inner_hit`](Widget::drag_inner_hit) 逐字一致（子件自身空间坐标 = 窗口坐标 + (dx,dy)，
    /// 故其屏幕矩形 = 自身矩形减去 (dx,dy)）。
    ///
    /// 为什么需要它：容器（ScrollView/Tab）的子件由宿主内部创建并持有，**不进主注册表**，
    /// 于是 DSL 在内层子件上声明的 `draggable`/`drop-target` 既无法参与坐标命中（顶层 map 里没有它），
    /// 起拖与落点都无从谈起。总线改为「先按 id 顶层取，取不到再向声明了内层缓存的容器逐个问」，
    /// 内层子件即与顶层组件同等可寻址。默认 `None`（非容器）。
    fn dnd_inner_find(&self, _id: u64) -> Option<(std::sync::Arc<std::sync::Mutex<Box<dyn Widget>>>, (f32, f32))> {
        None
    }

    // ===== M15·B1/B2 框架自动接管（同源拖拽落地，默认全部不介入 = 零回归）=====

    /// 声明「`draggable: true` 时默认同时是自身落点」的能力。
    ///
    /// 同源重排 / 分屏类组件（List/Tree/Table/Tab）覆写为 `true` 后，DSL 只写
    /// `draggable: true` 即可直接拖动重排，无需再重复声明 `drop-target: true`。
    /// 默认 `false`（行为与 A3 一致）。
    fn dnd_self_target_default(&self) -> bool {
        false
    }

    /// 同源拖拽时，源容器是否**独占**该落点坐标（优先于下钻内部子件）。
    ///
    /// 典型场景：把 Tab 标签拖到自己的内容区四缘请求分屏——即使内容区里另有一个
    /// `drop-target` 子件命中该坐标，也应由 Tab 消化（否则落点会被内层 List 抢走）。
    /// 默认 `false`（照常下钻）。
    fn owns_drag_drop_zone(&self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 拖拽悬停期间向源容器登记预览意图（如 Tab 分屏四缘高亮），返回是否需要重绘。
    fn dnd_set_preview(&mut self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 拖拽收尾（抬起 / 取消 / 未命中落点）清除预览意图，返回是否需要重绘。
    fn dnd_clear_preview(&mut self) -> bool {
        false
    }

    /// 框架自动落地「同源放置」：`src_index` 为起拖时的源行/项索引，`(x, y)` 为落点窗口坐标。
    ///
    /// 返回 [`DndAuto`]：`Ignored` 表示组件不处理（完全交应用侧 `@drop` 回调，与 A3 行为一致）。
    /// 注册表仅在**落点 id == 源 id**（同源）时调用，跨组件拖放仍由应用侧回调负责。
    fn dnd_auto_drop(&mut self, _src_index: Option<usize>, _x: f32, _y: f32) -> DndAuto {
        DndAuto::Ignored
    }

    // ===== M15·B4 文字选区拖拽（仅文本控件按需覆写，默认全部关闭 = 零回归）=====

    /// 声明「只有命中到具体可拖项（如文字选区）才起拖」的能力。覆写为 `true` 的组件（TextArea/RichEditor），
    /// 当按下未落在有效拖拽项上时，总线**不进入待拖（Pending）**——否则整块文本区都会被当成拖拽源，
    /// 与原生「按下拖动即扩展选区」冲突。默认 `false`（List/Tree/Table/Tab 等保持 A2/A3 行为：无项也进 Pending）。
    fn dnd_requires_item_source(&self) -> bool {
        false
    }

    /// 声明本组件能接收「文字选区」跨控件放置并在落点光标处插入（M15·B4 跨控件复制）。
    /// 默认 `false`。文本控件覆写为 `true` 后，把一段文字拖到本组件区域松手即由框架就地插入。
    fn dnd_accepts_text(&self) -> bool {
        false
    }

    /// 在落点坐标 `(x, y)` 处插入拖拽来的文字 `text`（M15·B4 跨控件复制），返回是否发生插入（需重绘）。
    /// 默认 `false`。仅由注册表在「落点声明 [`dnd_accepts_text`](Widget::dnd_accepts_text) 且拖起载荷为文本、
    /// 且源≠落点（未被同源接管消化）」时调用。
    fn dnd_insert_text(&mut self, _text: &str, _x: f32, _y: f32) -> bool {
        false
    }

    /// M15·B4 残余：当前文本快照。框架在**自动落地的文字拖拽**改动文本后据此补发 `@input`，
    /// 使 `text/value: {{field}}` 绑定的模型与逐键输入一样保持为权威源（否则下一次绑定重放会用旧文本盖掉拖拽结果）。
    /// 默认 `None`（非文本控件不参与）；`Input` / `TextArea` / `Code` / `RichEditor` 覆写。
    fn dnd_text_snapshot(&self) -> Option<String> {
        None
    }

    // ===== M16·② 光标形状自述（默认不表态 = 沿用系统光标）=====

    /// 当前希望窗口呈现的鼠标光标形状；`None` = 不表态（沿用默认箭头）。
    ///
    /// 注册表在一轮鼠标移动派发末尾逐个询问参与 hover 处理的组件，首个 `Some` 生效，
    /// 再交窗口层映射到平台光标。实现方只在**已处于**悬停/拖拽态时表态（形状由自身状态
    /// 推导，不重复做命中测试）；容器（Splitter/ScrollView/Tab）需下钻子件，使嵌套分隔条
    /// 无需注册表感知层级。默认 `None`。
    fn cursor_shape(&self) -> Option<crate::operation::cursor::CursorShape> {
        None
    }

    // ===== M22·B 通道逐帧驱动钩子（补齐「自定义组件无从获得节拍」的缺口）=====

    /// 声明本组件需要**逐帧驱动**（覆写了 [`tick`](Widget::tick) 的实现者必须同时返回 `true`）。
    ///
    /// 注册表在组件登记时据此收进 ticking 集合，`LoadingTick`（~30fps）只遍历该集合，
    /// 免为绝大多数静态组件做每帧空转遍历（与 `anim_widget_ids` 同一优化惯例）。
    /// 默认 `false`（不驱动）。
    fn wants_tick(&self) -> bool {
        false
    }

    /// 逐帧驱动回调：由 `LoadingTick` 以 ~30fps 调用，`now_ms` 为单调毫秒时间戳
    /// （与内置动画组件同源时钟，见 [`crate::common::time_compat`]）。
    ///
    /// 返回 `true` 表示内部状态已变化，注册表随即标脏本组件、由下一轮增量重绘呈现。
    /// M22 之前框架只有按具体内置类型 downcast 的动画驱动链（`tick_loading_widgets`），
    /// 应用侧经 B 通道注册的组件拿不到节拍；本钩子即该缺口的通用出口（自绘动画组件
    /// 如波纹/粒子/进度环只需覆写这两个方法即可动起来，无需改 core 任何 match 臂）。
    /// 默认 `false`（不驱动）。
    fn tick(&mut self, _now_ms: u64) -> bool {
        false
    }

    // ===== M22·B4 通用鼠标协议（自定义组件的按下/抬起/悬停出口，默认全部不介入 = 零回归）=====

    /// 基座命中链的**通用按下出口**：光标落在本组件矩形内时由注册表调用，`(x, y)` 为窗口坐标
    /// （与 [`get_position`](Widget::get_position) 同基准，容器内子件已由容器折算完毕）。
    ///
    /// 返回 `true` = 已消费本次按下，注册表随即标脏本组件并派发 `@click`（与内置 Button 同语义：
    /// **按下即派发**，不等抬起）。返回 `false` 则什么都不发生。
    ///
    /// 为什么需要它：`handle_mouse_click` 的基座分发原本是一长串「按内置具体类型 downcast」的分支，
    /// 应用侧经 B 通道注册的自定义组件既不进 `as_clickable` 门禁、也不匹配任何 downcast 臂，
    /// 于是永远走不到「改状态 → 标脏 → 派发事件」——它在 `.ui` 里声明的 `@click` 形同虚设
    ///（回调本已按 tag 无关地登记进 `callback_handlers`，只缺派发这一环）。本钩子即该缺口的
    /// 通用出口，新增应用侧组件无需回头改 core 的 match 臂。
    ///
    /// 参与门禁：复用 [`is_interactive`](Widget::is_interactive)——自定义组件要接本协议**必须
    /// 覆写 `is_interactive() = true`**（覆写后它也自动进入 ScrollView 等内容区的命中集合）。
    /// 内置组件一律不覆写本方法，故默认 `false` 的 no-op 对既有行为零影响。
    fn on_mouse_press(&mut self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 通用**抬起出口**：用于复位 `:pressed` 按下态（该态由 [`on_mouse_press`](Widget::on_mouse_press)
    /// 置位）。注册表在每轮鼠标释放时遍历调用，返回 `true` 表示状态变化需重绘。默认 `false`。
    fn on_mouse_release(&mut self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 通用**悬停出口**：注册表在每轮鼠标移动时以「光标当前是否落在本组件矩形内」调用，
    /// 实现方据此维护自身 hovered 态（即伪类 `:hover` 配色的取色来源）。
    ///
    /// 返回 `true` 表示状态跃变需重绘。等价于内置组件各自在 hover 链里的 downcast 臂，
    /// 但无需注册表认识具体类型。默认 `false`（不介入）。
    fn on_mouse_hover(&mut self, _hovered: bool) -> bool {
        false
    }

    /// 根据属性名设置属性值（用于 {{}} 绑定）
    /// 默认实现走公共兜底（width/height），各组件可覆盖以先委托派生宏 set_bound_attr
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // 默认仅处理与几何相关的通用属性 width/height（此处必须内联，
        // 不能调 widget_common_attr(&mut dyn Widget,..)，否则 &mut Self(?Sized)
        // 无法转 &mut dyn Widget）。各组件 override 时可先委托 set_bound_attr，
        // 再调用 widget_common_attr(self,..) 复用同样的 width/height 兜底。
        match attr_name {
            "width" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    let (_, h) = self.get_size();
                    self.set_size(v, h);
                }
            }
            "height" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    let (wd, _) = self.get_size();
                    self.set_size(wd, v);
                }
            }
            _ => { let _ = value; }
        }
    }
}

/// M15·B1/B2 框架自动接管同源放置的结果（由 [`Widget::dnd_auto_drop`] 返回）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DndAuto {
    /// 组件不处理：保持 A3 语义，完全交应用侧 `@drop` 回调。
    Ignored,
    /// 已完成同源行/项重排：`from` 为起拖索引、`to` 为**重排后**的新索引，
    /// 供注册表标脏并回写 View 绑定模型（保持模型为权威源）。
    Reordered { from: usize, to: usize },
    /// 已完成结构变化（如 Tab 标签拖入内容区四缘分屏），无模型顺序回写语义。
    Restructured,
}

/// M15·B2 「把第 `from` 行取出插到 `to`」这一移动对**旧索引 → 新索引**的映射。
///
/// List/Table/Tree 重排行时，选中/悬停/编辑/勾选等按下标存储的状态需按同一映射位移，
/// 否则高亮会跟到别的行上（与行重排本身一样「跟手」）。
pub fn dnd_mapped_index(index: usize, from: usize, to: usize) -> usize {
    if index == from {
        to
    } else if from < index && index <= to {
        // 被拖行从上方落下：中间区间整体前移一格
        index - 1
    } else if to <= index && index < from {
        // 被拖行从下方上提：中间区间整体后移一格
        index + 1
    } else {
        index
    }
}

/// 各组件 `set_attr` 的公共兜底：处理与几何相关的通用属性 `width`/`height`。
///
/// 派生宏 `BindableWidget` 生成的 `set_bound_attr` 覆盖组件自身字段后，未识别的
/// 属性统一交由此函数收尾，避免每个组件 override `set_attr` 时丢失默认的
/// width/height 支持（旧实现里一旦 override 就丢这两个分支）。
pub fn widget_common_attr(w: &mut dyn Widget, attr_name: &str, value: &str) {
    match attr_name {
        "width" => {
            if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                let (_, h) = w.get_size();
                w.set_size(v, h);
            }
        }
        "height" => {
            if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                let (wd, _) = w.get_size();
                w.set_size(wd, v);
            }
        }
        _ => { let _ = value; }
    }
}

pub trait Clickable: Widget {
    fn on_click(&mut self);
    fn set_click_callback(&mut self, callback: ClickCallback);
}

pub type WidgetPtr = Arc<Mutex<Box<dyn Widget>>>;

/// 整树重建运行期态快照的**类型擦除载荷**（M41·R1）。
///
/// 约定：每个组件定义自己的小结构体（如 `SplitterRuntimeState` / `TableRuntimeState`），
/// 只放「活在当前实例、无模型字段、无 `{{}}` 通道」的运行期态，必须 `Send + Sync`（
/// 载荷要跨 `clear()` → 重烘 → 回注 这一段传递，且件本身是 `Send`）。不要求 `Clone`/`Debug`：
/// 抓取即转移所有权，回注时由实现 downcast 取走。
pub type RuntimeState = Box<dyn std::any::Any + Send + Sync>;

pub struct WidgetRegistry {
    widgets: HashMap<u64, WidgetPtr>,
    dirty_widgets: HashSet<u64>,
    /// `{{}}` 绑定重放去重记忆表：`(widget_id, attr_name) → 上次下发的值字符串`。
    /// 每次事件回调后 `apply_attr_bindings` 会把全部绑定整体重放一遍（含设计器保活帧 tick
    /// 每帧一次）。原先仅 Label 的 text 有「值不变不标脏」守卫，其余组件（Button/Icon/…）
    /// 的任意绑定即使值没变也会 `dirty_widgets.insert` → 脏集合每帧恒非空 → `render_dirty_window`
    /// 的空短路失效 → 每帧强制 present。本表把「值未变即不标脏」泛化到所有组件所有属性：
    /// `w.set_attr` 照常调用（幂等、无副作用），只在**值与上次不同**时才登记脏。
    /// 安全性：整树重建后 `build_widgets_for_view_sync` 无条件 `request_full_render()` 兜底，
    /// 即便记忆表陈旧也有一帧全屏重绘刷净，不会残留未更新像素。
    attr_value_memo: HashMap<(u64, String), String>,
    reverse_bindings: HashMap<u64, String>,
    /// DSL 字符串 `id:` → 主注册表 widget id 的索引（方案 C：把「能否按 id 寻址」与组件
    /// 类型解耦）。由 `WidgetFactory::build_widgets_recursive` 在 `create_widget` + `insert`
    /// 之后按 `component.attributes["id"]` 登记：任何 tag 只要 DSL 写了 `id:` 就能被
    /// [`Self::with_widget_by_id`] 命中，无需组件自带 `id` 字段、也无需覆写 [`Widget::dsl_id`]。
    /// 只覆盖**进主注册表**的组件；宿主内部件（ScrollView/Tab 页/Splitter 面板等）不在
    /// 主表，仍由 [`Self::with_widget_by_id`] 的下钻路径兜底。
    /// 同名 id 以「先登记者为准」：比原「HashMap 遍历首个命中」更确定（后者迭代序不定）。
    dsl_index: HashMap<String, u64>,
    select_just_collapsed: bool,
    /// 标记是否需要全量渲染（如 Tree 从无数据变为有数据时）
    needs_full_render: bool,
    /// Overlay 层条目列表（弹框/下拉等覆盖层，最后渲染）
    overlay_entries: Vec<OverlayEntry>,
    /// 标记 overlay 是否刚发生变化（新增/移除），需要全量渲染
    overlay_changed: bool,
    /// 标记 overlay 是否刚被移除（需要全量渲染来恢复被遮挡的内容）
    overlay_removed: bool,
    /// 标记 overlay 层自身需要重绘（如 hovered_index 变化），不触发基础层重绘
    overlay_dirty: bool,
    /// overlay 移除后跳过下一次基础层 hover 处理，避免鼠标位置在原 overlay 区域触发误 hover
    skip_next_base_hover: bool,
    /// 当前正在拖拽的 widget ID（用于快速定位，避免遍历所有 widget）
    dragging_widget_id: Option<u64>,
    /// 独立的通知 Overlay 列表（通过 App::notification() 全局 API 触发）
    notification_entries: Vec<NotificationOverlay>,
    /// 通知 ID 计数器
    notification_id_counter: u64,
    /// 标记通知层自身需要重绘（如淡出动画），不触发基础层全量渲染
    notification_dirty: bool,
    /// 窗口宽度（用于 Dialog Overlay 渲染遮罩）
    pub window_width: f32,
    /// 窗口高度（用于 Dialog Overlay 渲染遮罩）
    pub window_height: f32,
    /// 动画组件 ID 集合（Loading/SpriteAnimation/FrameAnimation/PropertyAnimation），
    /// tick_loading_widgets 时只遍历这些组件，避免遍历所有 widgets
    anim_widget_ids: HashSet<u64>,
    /// M22·B 通道：覆写了 [`Widget::tick`] 的组件 id 集合（由 [`Widget::wants_tick`] 在
    /// [`insert`](WidgetRegistry::insert) 时采集）。`LoadingTick` 据此决定是否遍历驱动，
    /// 空集合时零开销跳过（与 `anim_widget_ids` 同构的快路径）。
    tickable_ids: HashSet<u64>,
    /// 需要重注册 overlay 的 widget ID（Select filterable 模式下 filter_text 变化时设置）
    pending_overlay_reregister: HashSet<u64>,
    /// ScrollView 内部（不在顶层 widgets 中）已展开 Select 的 widget 指针映射。
    /// 内部 Select 的 Overlay 由 ScrollView 冒泡注册，命中/外部收起时需通过此表
    /// 解析到实际 widget（顶层 widgets 查不到）。
    overlay_inner_sources: HashMap<u64, WidgetPtr>,
    /// 需要处理鼠标移动的 widget id 列表（懒缓存，见 mouse_handled_ids）。
    /// handle_mouse_move 原本遍历全部 self.widgets 并对每个做一长串 downcast，
    /// 对 Image/Divider 等无鼠标逻辑的组件纯属浪费；这里只缓存实现了 hover/点击逻辑的类型，
    /// 把每次鼠标移动的遍历与 downcast 开销从 O(全部widget) 降到 O(可交互widget)。
    mouse_ids: RefCell<Option<Vec<u64>>>,
    /// 表单字段映射：field_widget_id -> form_item_widget_id（用于失焦/变更自动校验）
    form_fields: HashMap<u64, u64>,
    /// 所有 FormItem 的 widget id（保持声明顺序，供整体校验/重置遍历）
    form_item_ids: Vec<u64>,
    /// 表单字段初始值快照：field_widget_id -> value（供 resetFields 还原）
    form_initial_values: HashMap<u64, String>,
    /// Canvas 高频鼠标事件（`@mousedrag`/`@mousemove`）上一次实际派发的时刻，按画布 widget id 记录。
    /// 配合 [`crate::component::widget::canvas::Canvas::event_throttle_ms`] 实现前缘节流：距上次派发
    /// 不足节流间隔的采样点被丢弃。时间戳置于注册表而非 Canvas，保持 Canvas 组件无状态约定。
    canvas_event_last_at: HashMap<u64, crate::common::time_compat::Instant>,
    /// 当前被光标悬停命中的 MouseArea widget id（QML containsMouse 状态机）。
    /// 用于在纯光标移动时比较前后命中区域，派发 @mouseenter/@mouseleave（进入/离开）
    /// 与 @mousemove（位置变化）。仅 hover-enabled 的 MouseArea 参与。
    mouse_area_hover: Option<u64>,
    /// 声明了 `@globalkeydown` 的组件 id（通常是 shell/根容器）：无论焦点在哪个组件，
    /// 只要窗口在前台收到按键，都会向这些 id 派发 `GlobalKeyDown`（value=组合编码），
    /// 由回调内部自行 match 关心的组合键。
    global_keydown_widgets: HashSet<u64>,
    /// 声明了 `@globalkeyup` 的组件 id（与 `global_keydown_widgets` 对称）。
    global_keyup_widgets: HashSet<u64>,
    /// 经 [`WidgetFactory::register_global_shortcut`] 编程式注册的精确组合快捷键：
    /// (组合编码, 合成 widget id)。命中时对合成 id 派发 `GlobalKeyDown`，
    /// 该 id 已在 `callback_handlers` 里以 (合成 id, GlobalKeyDown)->处理函数名 登记，
    /// 因而无需组件实体即可路由到 View 的 `#[callback]` 方法。
    global_shortcuts: Vec<(String, u64)>,
    /// M15 A2 内部拖拽（DnD）会话协调器（复用 A1 `DragCoordinator`），独立于各组件自理拖拽。
    drag: crate::event::drag::DragCoordinator,
    /// M15 A2 当前命中的放置落点 id（供 Overlay 幽灵/落点高亮；每帧移动刷新）。
    drag_last_target: Option<u64>,
    /// M15 A2 声明为可拖拽源的组件 id（A3 DSL `draggable` 经双路径填充）。
    draggable_ids: HashSet<u64>,
    /// M15 A2 声明为放置落点的组件 id（A3 DSL `drop-target` 经双路径填充）。
    drop_target_ids: HashSet<u64>,
    /// M15 拖拽幽灵影像状态（Active 时随光标更新、抬起/取消清空）。None 表示无行级预览。
    drag_ghost: Option<DragGhost>,
    /// M15 A3 拖拽源行的完整数据（类型擦除），按下时快照、`@drop` 事件携带供 downcast。
    drag_source_any: Option<Box<dyn std::any::Any + Send + Sync>>,
    /// M15 拖拽插入指示线矩形（屏幕坐标 `(x,y,w,h)`）：拖拽悬停行级落点时刷新，Overlay 绘横线。
    drag_insert_rect: Option<(f32, f32, f32, f32)>,
    /// M15·B1/B2 起拖时的源行/项索引（协调器在 release 内即复位载荷，故在此另存一份）。
    drag_source_index: Option<usize>,
    /// M15·B1/B2 **实际拥有被拖项的组件** `(id, 指针, 坐标折算偏移)`：顶层自身（如 Tab 标签头）或
    /// 下钻命中的内部子件（如 Tab 页面里的 List 行）。同源判定与自动接管都以该指针为准，
    /// 容器不会误吞内层组件的重排；`偏移` 为「窗口坐标 → 该组件自身空间」折算量（顶层恒为 `(0,0)`）。
    drag_source_owner: Option<(u64, WidgetPtr, (f32, f32))>,
    /// M15·B1/B2 框架自动接管已完成的同源重排：`(组件 id, from, to)`，
    /// 供 app 层在本次事件派发后把新顺序回写 View 绑定模型（模型仍为权威源）。
    dnd_reorder_pending: Option<(u64, usize, usize)>,
    /// M15·C3 常驻层把手：把手组件 id → `(层 ui_name, 语义)`（DSL `layer-dock`/`layer-strip` 登记）。
    /// 拖起这些组件不为了搬数据，而是请求框架改该常驻层的停靠位/条带厚度。
    layer_handles: HashMap<u64, (String, crate::ui::persistent_layer::LayerHandleMode)>,
    /// M15·C3 本次把手拖放排出的请求（含释放点）：app 层取出后调
    /// [`crate::ui::persistent_layer::apply_layer_drag`] 落地并触发重排。
    dnd_layer_pending: Option<crate::ui::persistent_layer::LayerDragRequest>,
    /// M16·②：本轮鼠标移动汇总出的光标形状意图（`None` = 无组件表态，沿用系统默认）。
    /// 由 `handle_mouse_move` 开头清零、命中循环末尾写入。
    cursor_shape: Option<crate::operation::cursor::CursorShape>,
    /// M16·②：上一次已交窗口应用的光标形状（与 `cursor_shape` 比较以去重，
    /// 使 OS 光标设置只在**变化**时发生，而非每次鼠标移动都调）。
    cursor_applied: Option<crate::operation::cursor::CursorShape>,
    /// 底层（非 ScrollView）Tooltip 悬停气泡状态机：当前正被光标悬停、且已在 Overlay 层
    /// 注册气泡的顶层 Tooltip widget id（`None` = 无）。`handle_mouse_move` 命中循环按矩形
    /// 命中刷新：进入目标区即注册气泡 Overlay、离开即注销，与 ScrollView 内部同构，但作用于
    /// 全局注册表里的顶层 Tooltip（工具条等普通布局因此也能悬浮弹提示，不再受 ScrollView 限制）。
    base_tooltip_hover: Option<u64>,
    /// M24·E1（Option C 真父链冒泡）：主递归构建期登记的「子件 widget id → 直接父容器 widget id」
    /// 单向映射。仅覆盖经 [`WidgetFactory::build_widgets_recursive`](crate::ui::widget_factory::WidgetFactory)
    /// 主递归落入本注册表的组件（顶层 `Window`/布局容器 `VLayout`/`HLayout`/`BoxLayout` 及其中嵌套件）；
    /// 由宿主内部创建持有的子件（ScrollView 内容 / Dialog、Splitter、Tab 页内件）**不进主表、无此父链**，
    /// 其冒泡语义仍由各自宿主的 `take_pending_events()` 上抛承担（本映射不介入，避免与既有单层上抛双轨）。
    /// 冒泡检测见 [`WidgetRegistry::bubble_events`]。整树重建（`clear`）后由构建期重放，无需手动清旧。
    widget_parents: HashMap<u64, u64>,
    /// M24·E1 冒泡阻断配置：widget id → 该件声明「命中后哪些事件不再上抛父链」的集合。
    /// DSL `stop-propagation`（E2）与 `global_api::set_widget_stop_propagation`（E3）是它的两个写入端，
    /// 读取端只有 [`WidgetRegistry::bubble_events`] 一处（保证「两套配置、一套阻断实现」不分叉）。
    stop_propagation_config: HashMap<u64, StopPropagation>,
    /// 主树 Badge 组件 id 收集表（整页末尾统一合成徽标标记用，见 [`Self::render_badge_marks`]）。
    /// 由 `WidgetFactory::render_widgets_recursive` 在主递归命中 Badge 时追加其 `layout.id`；
    /// `render_tree_for_view_sync` 每次整树渲染入口先 [`Self::reset_badge_marks`] 再收集，
    /// 故始终只反映本视图**主树**的徽标——ScrollView/Splitter/Tab/Dialog 自渲染子树内的
    /// 徽标不经主递归、天然不入表，其标记仍由宿主按视口裁剪内联绘制，不受末尾统一合成影响。
    /// 存 id（非指针）：已销毁的徽标经 [`Self::get`] 落空自动跳过，无悬垂引用；
    /// 用 [`RefCell`] 内部可变（同 `mouse_ids` 范式），使 `render_widgets_recursive(&self)` 可登记。
    badge_mark_widget_ids: RefCell<Vec<u64>>,
    /// M33·K1 焦点链的**源树快照**：由 `WidgetFactory` 在每次顶层建表后写入本视图折叠完毕的
    /// `Vec<Component>`（[`Self::set_focus_source`]）。[`Self::current_focus_chain`] 据此前序遍历、
    /// 结合主注册表实际建件情况现算焦点链，故 Tab 每次按键都拿到最新链（重建件后自动反映）。
    /// 只作源树只读快照、不参与渲染/命中，不改既有 widget 生命周期。
    focus_source: Vec<Component>,
    /// M33·K1 **中心焦点指针**：当前拥有键盘焦点的 widget id（`None`=无）。
    /// 与逐件 `is_focused` 取并集：文本件仍需自身 `is_focused` 才能编辑，本指针则统一驱动
    /// Tab 遍历起点、通用焦点环绘制与浮层焦点归还。写入点：Tab 遍历、[`Self::clear_base_layer_focus_and_hover`]
    /// 末尾归位、鼠标点击后经 [`Self::focus_id_hit_in_chain`] 按几何命中回填。
    focused_id: Option<u64>,
    /// M33·K2 模态焦点域栈：浮层（Dialog/Drawer/FloatLayout）打开时压入一帧，记录打开前焦点
    /// 与该浮层的可聚焦件作用域；Tab 遍历在栈非空时**封闭**于栈顶作用域、关闭时**归还** opener 焦点。
    /// 用栈天然支持嵌套（两层 Dialog 各压各弹）。
    modal_stack: Vec<ModalFrame>,
    /// M34·H2 **当前**事件派发期间换入主表的浮层宿主内容子件作用域（`None` = 不在作用域内）。
    /// 由 [`Self::begin_host_scope`] 在通用链入口置入、[`Self::end_host_scope`] 在派发末尾换回真实主表。
    /// 作用域内被读的门：Overlay 命中/遮挡判定（宿主自身条目视为透明）、基座循环的宿主转发臂
    /// （避免宿主把自己刚被子件消费过的点击再吞成「关闭/重注册」）。
    host_scope: Option<HostScopeState>,
    /// M34·H2 上一次**按下**命中的浮层宿主 id：抬起/拖拽必须回到同一宿主作用域，
    /// 否则「在抽屉里按下 Slider、拖出面板再松手」会丢复位（按下与抬起分属两次派发，
    /// 抬起点已不在子件矩形内 ⇒ 不能再靠坐标重新判定）。
    last_press_host: Option<u64>,
    // ============================= M26 状态机与隐式动画 =============================
    //
    // 以下四个声明表由 `WidgetFactory::register_view_with_box` 经 `collect_state_declarations` 构建期
    // 摘除解析后写入（`set_state_declarations`），按**宿主 widget id** 分组。⚠ [`Self::clear`] 不清这四张表：
    // resize/热重载走 `build_widgets_for_view_sync` 传入的 `view_info.components` 已不含结构标签、且复用同一
    // registry Arc，若随 `clear()` 抹掉则重建后声明丢失、状态机永久失效。宿主 id = `Component.id`（跨重建稳定）。
    /// 宿主 id → 命名视觉状态列表（声明顺序即优先级，`reconcile_states` 取首个 `when` 为真者）。
    visual_states: HashMap<u64, Vec<crate::app::state::VisualStateDef>>,
    /// 宿主 id → 状态跃变过渡列表（跃变时逐覆盖属性匹配 `from`/`to`/`property`）。
    state_transitions: HashMap<u64, Vec<crate::app::state::StateTransitionDef>>,
    /// 宿主 id → 隐式动画列表（`set_widget_attr` 写入时匹配 `property`）。
    implicit_anims: HashMap<u64, Vec<crate::app::state::ImplicitAnimDef>>,
    /// 宿主 id → `(属性名 → 基态字面量)`：补间 `from` 与状态回基态的回落来源（`attr_value_memo` 未命中时）。
    state_base_values: HashMap<u64, HashMap<String, String>>,
    /// 每宿主上一激活状态名（`None` = 基态）。`reconcile_states` 据此判跃变；同样不随 `clear()` 清，
    /// 使 resize 后仍记得当前态、不重复下发。
    active_state: HashMap<u64, Option<String>>,
    /// 在途补间（状态过渡 + 隐式动画共用一条时间轴），由 `tick_loading_widgets` 每帧驱动。
    /// 随 `clear()` 清空（整树重建 = 新实例，旧补间目标已失效）。
    active_tweens: Vec<StateTween>,
    /// 本轮是否处于高频回调派发中（= `callback_pump::is_high_frequency`）：为真时状态过渡与隐式
    /// 动画一律落立即赋值、不起补间（V4「高频零补间」）。由 `invoke_callback` 前后置/清。
    pub(crate) in_high_freq_round: bool,
}

/// M24·E1 某组件的冒泡阻断范围（`stop_propagation_config` 的值域）。
///
/// 只表达「阻断哪些事件类型」，不含「是否阻断」之外的语义；`All` = 该件全部可冒泡事件都阻断，
/// `Events` = 仅列出的事件类型阻断（其余照旧上抛）。DSL 与 global_api 双通道折叠成同一种形态，
/// 由 [`WidgetRegistry::is_stop_configured`] 统一判定，杜绝两套判断口径漂移。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopPropagation {
    /// 阻断该件全部可冒泡事件（DSL `stop-propagation: true`）。
    All,
    /// 仅阻断列出的事件类型（DSL `stop-propagation: "click,change"` / `set_widget_stop_propagation(&[..])`）。
    Events(std::collections::HashSet<EventType>),
}

impl StopPropagation {
    /// 给定事件类型是否落在本件的阻断范围内。
    pub fn blocks(&self, event_type: EventType) -> bool {
        match self {
            StopPropagation::All => true,
            StopPropagation::Events(set) => set.contains(&event_type),
        }
    }
}

/// M33·K2 模态焦点域栈帧：一个打开的浮层（Dialog/Drawer/FloatLayout）对应一帧。
///
/// - `source_id`：宿主浮层的 widget id（供关闭时反查归还）；
/// - `opener_focus`：打开前的中心焦点 id（关闭后归还目标，判据 2 后半）；
/// - `scope_ids`：该浮层聚焦域内的可聚焦件 id（主注册表件按 id、浮层内部件经
///   `focusable_inner_ids` 钩子取），Tab 在栈非空时只在此子序列内循环（判据 1 前半：出不去）。
pub struct ModalFrame {
    pub source_id: u64,
    pub opener_focus: Option<u64>,
    pub scope_ids: Vec<u64>,
}

/// M34·H2 一次事件派发期间的「浮层宿主内容子件临时主表化」状态（见 [`Widget::host_content_children`]）。
///
/// 只做一件事：把宿主的 `Vec<(id, 子件)>` **换入** [`WidgetRegistry::widgets`]，让覆盖 35+ 组件的
/// 通用分发链原样服务这些子件，派发结束再把换出前的真实主表放回。子件坐标即窗口绝对坐标，
/// 故通用链的矩形命中、焦点链、Overlay 注册全部天然成立，无需宿主各写一份白名单分发。
pub struct HostScopeState {
    /// 换入作用域的宿主（Dialog / Drawer）widget id。
    pub host_id: u64,
    /// 换入的子件 id 集合：结束时据此识别「哪些条目是本轮临时件」，做 Overlay 源迁移与焦点回填。
    pub child_ids: HashSet<u64>,
    /// 被换出的真实主表，结束时原样放回（只换 `widgets` 一项，其余注册表状态全程不动）。
    saved_widgets: HashMap<u64, WidgetPtr>,
}

/// M26：一条在途补间（状态过渡与隐式动画共用）。与 `PropertyAnimation` 同一 `EasingCurve`+时间轴口径，
/// 但轻量为「向宿主某属性写值」——不建可视件。由 `tick_loading_widgets` 每帧按 `now_ms` 推进：
/// `progress = (now_ms - start_ms) / duration_ms`（钳到 1），经 `easing.apply` 得缓动进度，对 `from`/`to`
/// 两个 [`TweenValue`] 逐帧插值写回目标件；`progress>=1` 即完成并从 `active_tweens` 移除、终值固化进 `attr_value_memo`。
pub struct StateTween {
    /// 目标宿主 widget id。
    pub target: u64,
    /// 目标属性名。
    pub attr: String,
    /// 起始值（已从字符串解析）。
    pub from: crate::component::widget::property_animation::TweenValue,
    /// 目标值（已解析）。
    pub to: crate::component::widget::property_animation::TweenValue,
    /// 补间时长（毫秒）。
    pub duration_ms: u64,
    /// 缓动曲线。
    pub easing: crate::component::widget::property_animation::EasingCurve,
    /// 起补时刻（`tick_loading_widgets` 首次见到的 `now_ms`；0 = 尚未锚定）。
    pub start_ms: u64,
}

/// M26·V1：把 `when` 经唯一求值器得到的字符串折成布尔真值。口径对齐 `interp::truth`（求值失败由
/// 调用侧的 `None` 分支处理 ⇒ 不激活）：空串 / `"false"`（不分大小写）为假；可转数者按 `!= 0`；
/// 其余非空串（含比较/逻辑表达式求出的 `"true"`）为真。仅依赖视图字段真值，不引入第二求值器。
fn when_truthy(val: &str) -> bool {
    let t = val.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("false") {
        return false;
    }
    if let Ok(n) = t.parse::<f64>() {
        return n != 0.0;
    }
    true
}

/// M26·V5：「状态覆盖与 `{{}}` 绑定争同一属性」的去重告警表（同 `(host, attr)` 只 `warn` 一次，
/// 口径对齐 [`warn_unknown_tag_once`]，避免每轮跃变刷屏）。
static STATE_CONFLICT_WARNED: once_cell::sync::Lazy<std::sync::RwLock<HashSet<String>>> =
    once_cell::sync::Lazy::new(|| std::sync::RwLock::new(HashSet::new()));

/// 某宿主某属性同时被状态覆盖块与 `{{}}` 绑定声明时告警一次（绑定优先、状态让位）。
fn warn_state_conflict_once(host: u64, attr: &str) {
    let key = format!("{host}\u{1}{attr}");
    let need_warn = {
        let mut set = STATE_CONFLICT_WARNED.write().unwrap();
        set.insert(key)
    };
    if need_warn {
        tracing::warn!(
            "M26·V5: 宿主 {} 的属性 `{}` 同时被 VisualState 覆盖块与模板绑定声明——绑定优先，状态覆盖已跳过（不生效）",
            host,
            attr
        );
    }
}

// ==================== M33·K1 焦点链（纯函数，供无头单测与运行期共用）====================

/// 读组件布尔属性：`true`/`false`；缺省返回 `None` 表示「未声明」，由调用方决定默认。
/// 兼容 `AttrValue::Bool` 与字符串 `"true"`/`"false"` 两种存法。
fn focus_attr_bool(c: &Component, name: &str) -> Option<bool> {
    match c.attributes.get(name) {
        Some(AttrValue::Bool(b)) => Some(*b),
        Some(AttrValue::String(s)) => match s.as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// 读组件数值属性（`tab-index` 用）。
fn focus_attr_number(c: &Component, name: &str) -> Option<f32> {
    match c.attributes.get(name) {
        Some(AttrValue::Number(n, _)) => Some(*n),
        _ => None,
    }
}

/// M33·K1：从源组件树**前序遍历**收集可聚焦件的 widget id，产出 Tab 焦点链。纯函数、可单测。
///
/// 入链条件（全满足）：
/// - `focus_util::is_focusable_tag(tag)` 命中白名单；
/// - 未 `hidden`（复用 `locate::is_hidden_component` 级联口径，命中即整棵子树跳过）；
/// - `visible != false`、`enabled != false`、`disabled != false`；
/// - 未显式 `focusable: false`（逐件 opt-out）；
/// - `is_built(id)` 为真（该 id 已在主注册表建件；宿主内部件不在主表 ⇒ 跳过，交 K2 作用域处理）。
///
/// 排序键：`tab-index>0` 者按升序优先；其余（`<=0`/缺省）按树序，稳定排在 `>0` 组之后。
pub fn collect_focus_chain(components: &[Component], is_built: &dyn Fn(u64) -> bool) -> Vec<u64> {
    let mut hits: Vec<(i64, u64, u64)> = Vec::new(); // (tab_index, 树序, id)
    let mut seq: u64 = 0;
    collect_focus_walk(components, is_built, &mut hits, &mut seq);
    hits.sort_by(|a, b| {
        let ga = if a.0 > 0 { 0 } else { 1 };
        let gb = if b.0 > 0 { 0 } else { 1 };
        ga.cmp(&gb)
            .then_with(|| if a.0 > 0 && b.0 > 0 { a.0.cmp(&b.0) } else { a.1.cmp(&b.1) })
    });
    hits.into_iter().map(|(_, _, id)| id).collect()
}

/// [`collect_focus_chain`] 的前序递归体（独立成函数以便携带 `seq` 计数跨子树连续）。
fn collect_focus_walk(
    components: &[Component],
    is_built: &dyn Fn(u64) -> bool,
    hits: &mut Vec<(i64, u64, u64)>,
    seq: &mut u64,
) {
    for c in components {
        // hidden 级联截断（与建件/布局同口径）：命中即整棵子树不入链。
        if huiyu_gui_ui::tree::locate::is_hidden_component(c) {
            continue;
        }
        let visible_ok = focus_attr_bool(c, "visible").unwrap_or(true);
        let enabled_ok =
            focus_attr_bool(c, "enabled").unwrap_or(true) && !focus_attr_bool(c, "disabled").unwrap_or(false);
        let focusable_opt_out = focus_attr_bool(c, "focusable") == Some(false);
        if crate::component::widget::focus_util::is_focusable_tag(&c.tag)
            && visible_ok
            && enabled_ok
            && !focusable_opt_out
            && is_built(c.id)
        {
            *seq += 1;
            let ti = focus_attr_number(c, "tab-index").unwrap_or(0.0) as i64;
            hits.push((ti, *seq, c.id));
        }
        collect_focus_walk(&c.children, is_built, hits, seq);
    }
}

/// 在源树快照里按 id 前序查 tag（供 Tab 放行判定、焦点环是否自绘判定、键盘激活判定共用）。
fn find_tag_walk(components: &[Component], id: u64) -> Option<String> {
    for c in components {
        if c.id == id {
            return Some(c.tag.clone());
        }
        if let Some(t) = find_tag_walk(&c.children, id) {
            return Some(t);
        }
    }
    None
}

// ==================== M33·K4 无障碍树遍历（纯函数，供门面与无头单测共用）====================

/// 读组件文本属性（`accessible-name`/`accessible-role` 及回退的 `text`/`label`/`title` 用）。
/// 兼容以字符串形态存的字面量/插值/模板/表达式；其余类型视为未声明。
fn a11y_attr_text(c: &Component, name: &str) -> Option<String> {
    match c.attributes.get(name) {
        Some(AttrValue::String(s))
        | Some(AttrValue::Interpolation(s))
        | Some(AttrValue::Template(s))
        | Some(AttrValue::Expression(s)) => Some(s.clone()),
        _ => None,
    }
}

/// 标签 → 默认可访问性角色（未写 `accessible-role` 时的兜底映射；不在此表者出 `generic`）。
/// 口径见 `documents/accessibility.md`，刻意与 K1 可聚焦白名单解耦（角色描述语义、非可聚焦性）。
pub fn default_a11y_role(tag: &str) -> String {
    let r = match tag {
        "Button" => "button",
        "Input" | "TextArea" => "textbox",
        "Label" => "text",
        "CheckBox" => "checkbox",
        "List" => "list",
        "Table" => "table",
        "Tree" => "tree",
        _ => "generic",
    };
    r.to_string()
}

/// 从源组件树**前序遍历**产出无障碍树节点集合（[`crate::component::widget::a11y::A11yNode`]）。纯函数、可单测。
///
/// 逐节点规则（见 `documents/accessibility.md`）：
/// - `accessible-hidden: true` ⇒ **整节点连同子树不进树**（判据 4）；
/// - `role` = `accessible-role`，否则 [`default_a11y_role`] 按 tag 映射；
/// - `name` = `accessible-name`，否则回退 `text`/`label`/`title`；
/// - `enabled` = `enabled`（缺省 `true`）且非 `disabled`（缺省 `false`）——禁用件仍进树、带状态位；
/// - `visible` = 非 `is_hidden_component`（框架 `hidden`）且 `visible != false`；
/// - `hidden_from_a11y` 恒 `false`（命中者已被首条剔除）。
pub fn build_a11y_nodes(components: &[Component]) -> Vec<crate::component::widget::a11y::A11yNode> {
    let mut out = Vec::new();
    for c in components {
        if focus_attr_bool(c, "accessible-hidden") == Some(true) {
            continue;
        }
        let role = a11y_attr_text(c, "accessible-role").unwrap_or_else(|| default_a11y_role(&c.tag));
        let name = a11y_attr_text(c, "accessible-name")
            .or_else(|| a11y_attr_text(c, "text"))
            .or_else(|| a11y_attr_text(c, "label"))
            .or_else(|| a11y_attr_text(c, "title"));
        let enabled =
            focus_attr_bool(c, "enabled").unwrap_or(true) && !focus_attr_bool(c, "disabled").unwrap_or(false);
        let visible = !huiyu_gui_ui::tree::locate::is_hidden_component(c)
            && focus_attr_bool(c, "visible").unwrap_or(true);
        let children = build_a11y_nodes(&c.children);
        out.push(crate::component::widget::a11y::A11yNode {
            role,
            name,
            enabled,
            visible,
            hidden_from_a11y: false,
            children,
        });
    }
    out
}

// ==================== M33·K1 焦点链（registry 级行为）====================
impl WidgetRegistry {
    /// 写入源树快照：`WidgetFactory` 每次顶层建表后调用，把本视图折叠完毕的 `Vec<Component>` 存入，
    /// 供 [`current_focus_chain`] 现算焦点链。只作只读快照，不参与渲染/命中，不改 widget 生命周期。
    pub fn set_focus_source(&mut self, components: &[Component]) {
        self.focus_source = components.to_vec();
    }

    /// 现算当前 Tab 焦点链（每次按键都反映最新建件情况：重建件后自动纳入）。
    pub fn current_focus_chain(&self) -> Vec<u64> {
        collect_focus_chain(&self.focus_source, &|id| self.widgets.contains_key(&id))
    }

    /// 按 id 在源树快照里查 tag。
    pub fn find_tag_in_focus_source(&self, id: u64) -> Option<String> {
        find_tag_walk(&self.focus_source, id)
    }

    /// 当前焦点件是否为「合法吃 Tab 缩进」的文本编辑器（Code/TextArea/RichEditor）。
    fn focused_is_text_editor(&self) -> bool {
        match self.focused_id {
            Some(id) => self
                .find_tag_in_focus_source(id)
                .map(|t| crate::component::widget::focus_util::eats_tab_for_indent_tag(&t))
                .unwrap_or(false),
            None => false,
        }
    }

    /// 给定 id 的件是否可点击（合成键盘 `@click` 的前置判定；`as_clickable` 需可变借用）。
    fn widget_is_clickable(&self, id: u64) -> bool {
        let Some(wptr) = self.resolve_widget_by_id(id) else {
            return false;
        };
        match wptr.lock() {
            Ok(mut w) => w.as_clickable().is_some(),
            Err(_) => false,
        }
    }

    /// 设/清某件**自身**的焦点态（仅 Input/TextArea/RichEditor/Code 有 `set_focused`、Select 有 `is_focused`）。
    /// 这些件靠自身焦点态绘制聚焦边界，故 Tab 落焦时需置起；其余可聚焦件无自带焦点态，交通用焦点环
    /// （[`render_focus_ring`]）反映，无需在此置位。
    fn set_widget_focused_state(&mut self, id: u64, focused: bool) {
        use crate::component::widget::{
            code::Code, input::Input, rich_text::RichEditor, select::Select, textarea::TextArea,
        };
        let Some(wptr) = self.resolve_widget_by_id(id) else {
            return;
        };
        if let Ok(mut w) = wptr.lock() {
            if let Some(input) = w.as_any_mut().downcast_mut::<Input>() {
                input.set_focused(focused);
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<TextArea>() {
                ta.set_focused(focused);
            } else if let Some(re) = w.as_any_mut().downcast_mut::<RichEditor>() {
                re.set_focused(focused);
            } else if let Some(code) = w.as_any_mut().downcast_mut::<Code>() {
                code.set_focused(focused);
            } else if let Some(sel) = w.as_any_mut().downcast_mut::<Select>() {
                sel.is_focused = focused;
            } else {
                return;
            }
            self.dirty_widgets.insert(id);
        }
    }

    /// 有效焦点链：K2 模态栈非空时**封闭**于栈顶作用域（主链按 `scope_ids` 过滤）；否则取全链。
    fn effective_focus_chain(&self) -> Vec<u64> {
        match self.modal_stack.last() {
            None => self.current_focus_chain(),
            Some(frame) => {
                let scoped: Vec<u64> = self
                    .current_focus_chain()
                    .into_iter()
                    .filter(|id| frame.scope_ids.contains(id))
                    .collect();
                // 栈顶作用域件可能全为浮层内部件（不在主注册表 ⇒ 主链过滤后为空）⇒ 退化用 scope 原序，
                // 保证 Tab 仍在域内循环（判据 1 前半：出不去）。
                if scoped.is_empty() {
                    frame.scope_ids.clone()
                } else {
                    scoped
                }
            }
        }
    }

    /// 纯逻辑沿链前后移动（环绕）：给定链与当前 id、方向，返回新 id；空链返回 `None`。
    /// 当前 id 不在链上（如件已销毁/被过滤）⇒ forward 取链首、backward 取链尾。
    fn advance_focus(chain: &[u64], current: Option<u64>, forward: bool) -> Option<u64> {
        if chain.is_empty() {
            return None;
        }
        let len = chain.len();
        match current.and_then(|c| chain.iter().position(|&x| x == c)) {
            None => Some(if forward { chain[0] } else { chain[len - 1] }),
            Some(i) => Some(if forward {
                chain[(i + 1) % len]
            } else {
                chain[(i + len - 1) % len]
            }),
        }
    }

    /// Tab/Shift-Tab 遍历：清当前焦点（顺带提交文本编辑的 `@blur/@change`）→ 沿有效链推进 → 置新焦点。
    /// 返回失焦件产生的事件（Tab 键本身被消费、不再派发业务）。
    fn handle_tab_navigation(&mut self, forward: bool) -> Vec<Event> {
        let mut events = Vec::new();
        let prev = self.focused_id;
        self.clear_base_layer_focus_and_hover(&mut events, None);
        let chain = self.effective_focus_chain();
        match Self::advance_focus(&chain, prev, forward) {
            Some(nid) => {
                self.focused_id = Some(nid);
                self.set_widget_focused_state(nid, true);
                self.dirty_widgets.insert(nid);
                if let Some(p) = prev {
                    self.dirty_widgets.insert(p);
                }
                // 焦点环绘于 overlay 末层，需整帧重绘以让旧环消失、新环浮现。
                self.needs_full_render = true;
            }
            None => {
                self.focused_id = None;
            }
        }
        events
    }

    /// 面向门面的向前/向后移焦（`global_api::focus_next/focus_prev`；调试/测试用）。
    pub fn focus_next(&mut self) -> Vec<Event> {
        self.handle_tab_navigation(true)
    }
    pub fn focus_prev(&mut self) -> Vec<Event> {
        self.handle_tab_navigation(false)
    }

    /// 中心焦点指针只读访问（`global_api::focused_widget_id`）。
    pub fn focused_widget_id(&self) -> Option<u64> {
        self.focused_id
    }

    /// 鼠标命中几何：在有效焦点链中取**面积最小**的、矩形包含 `(x,y)` 的件 id（最具体者优先）。
    /// 供 `handle_mouse_click` 末尾把中心焦点指针跟随到被点件（使随后 Tab 从此件续遍历）。
    fn focus_id_hit_in_chain(&self, x: f32, y: f32) -> Option<u64> {
        let chain = self.current_focus_chain();
        let mut best: Option<(f32, u64)> = None;
        for id in chain {
            if let Some(wptr) = self.widgets.get(&id) {
                if let Ok(w) = wptr.lock() {
                    let (wx, wy) = w.get_position();
                    let (ww, wh) = w.get_size();
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        let area = ww * wh;
                        if best.map(|(a, _)| area < a).unwrap_or(true) {
                            best = Some((area, id));
                        }
                    }
                }
            }
        }
        best.map(|(_, id)| id)
    }

    /// 绘制通用焦点环：对 `focused_id` 件矩形画一圈 2px 圆角描边（走主题色 `focus_ring_color`，不硬编码）。
    /// 仅对「无自带焦点态」的件（[`needs_generic_focus_ring`]）画；文本/下拉类件自绘聚焦边界，跳过避免双框。
    /// 由 `render_overlays` 末尾调用，故恒压在最上层（含浮层内焦点件）。
    pub fn render_focus_ring(&self, render: &mut dyn Render) {
        let id = match self.focused_id {
            Some(id) => id,
            None => return,
        };
        let tag = match self.find_tag_in_focus_source(id) {
            Some(t) => t,
            None => return,
        };
        if !crate::component::widget::focus_util::needs_generic_focus_ring(&tag) {
            return;
        }
        let wptr = match self.resolve_widget_by_id(id) {
            Some(w) => w,
            None => return,
        };
        let (x, y, w, h) = if let Ok(wg) = wptr.lock() {
            let (px, py) = wg.get_position();
            let (sw, sh) = wg.get_size();
            (px, py, sw, sh)
        } else {
            return;
        };
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        use huiyu_gui_graphics::attr::{DrawAttr, StrokeAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color::Color;
        use huiyu_gui_ui::style::color_style::ColorStyle;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        let theme = crate::theme::get_theme();
        let fr = &theme.focus_ring_color;
        let ring = Color::rgb(fr.red, fr.green, fr.blue);
        let pad = 2.0f32;
        let rect = Rectangle::new_with_radius(
            (x - pad) as i32,
            (y - pad) as i32,
            (w + pad * 2.0) as i32,
            (h + pad * 2.0) as i32,
            Radius::new_with_same(Unit::Px(3)),
        );
        let attr = DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(ring)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
    }

    // ==================== M33·K2 模态焦点域（封闭 + 归还）====================

    /// 压入一帧模态作用域：记录打开前的中心焦点 `opener_focus`，以及该浮层的可聚焦件 `scope_ids`。
    /// 由 [`sync_modal_frames`](Self::sync_modal_frames) 在检测到浮层新置可见时调用；单测亦可直接驱动以验证嵌套 LIFO。
    pub fn push_modal_frame_with_scope(&mut self, source_id: u64, scope_ids: Vec<u64>) {
        self.modal_stack.push(ModalFrame {
            source_id,
            opener_focus: self.focused_id,
            scope_ids,
        });
    }

    /// 弹出栈顶模态帧并**归还**焦点：恢复 `focused_id` 为该帧记录的 `opener_focus`（若仍建件存活），
    /// 对其置起焦点态、标脏。opener 已销毁/为空 ⇒ 焦点置 `None`。返回是否发生了弹出（供上层决定是否整帧重绘）。
    pub fn pop_modal_and_restore(&mut self) -> bool {
        let Some(frame) = self.modal_stack.pop() else {
            return false;
        };
        match frame.opener_focus {
            Some(id) if self.widgets.contains_key(&id) => {
                self.focused_id = Some(id);
                self.set_widget_focused_state(id, true);
                self.dirty_widgets.insert(id);
                true
            }
            _ => {
                self.focused_id = None;
                true
            }
        }
    }

    /// 收集某模态宿主（Dialog/Drawer/FloatLayout）当前可见时应纳入的聚焦作用域 id：
    /// 经宿主 [`Widget::focusable_inner_ids`] 钩子取浮层内部件（不在主注册表）。
    fn collect_modal_scope(&self, source_id: u64) -> Vec<u64> {
        if let Some(wptr) = self.resolve_overlay_source(source_id) {
            if let Ok(w) = wptr.lock() {
                return w.focusable_inner_ids();
            }
        }
        Vec::new()
    }

    /// 判定给定 widget id 是否为「当前可见的模态宿主」（Dialog/Drawer/FloatLayout 且 `is_visible`）。
    fn modal_host_is_visible(&self, id: u64) -> bool {
        let Some(wptr) = self.widgets.get(&id) else {
            return false;
        };
        match wptr.lock() {
            Ok(w) => {
                use crate::component::widget::{dialog::Dialog, drawer::Drawer, float_layout::FloatLayout};
                if let Some(d) = w.as_any().downcast_ref::<Dialog>() {
                    return d.is_visible;
                }
                if let Some(d) = w.as_any().downcast_ref::<Drawer>() {
                    return d.is_visible;
                }
                if let Some(f) = w.as_any().downcast_ref::<FloatLayout>() {
                    return f.is_visible;
                }
                false
            }
            Err(_) => false,
        }
    }

    /// 依据各浮层宿主当前 `is_visible` 状态**协调**模态栈。
    ///
    /// 为什么不钩 `register_overlay`/`unregister_overlay`：`process_overlay_reregister` 对每个 pending
    /// id 先注销再按 `is_visible` 重注册（对话框每打字一次都 churn），若挂在该链上会每次按键误弹误压。
    /// 改以「可见性 reconcile」为唯一真相（对 churn 稳定）：
    /// - 栈里已不可见（宿主隐藏/销毁）的帧 ⇒ 自顶向下逐出并归还（多个隐藏时归还最深关闭者的 opener）；
    /// - 新置可见、尚未入栈的宿主 ⇒ 依 `overlay_entries` 叠放序（不足则按 id 升序兜底）压栈、捕获 opener + scope。
    ///
    /// 由 `handle_key_event`/`handle_mouse_click` 入口调用，使 Tab 遍历与焦点归还始终反映最新可见性。
    pub fn sync_modal_frames(&mut self) {
        // 1. 当前可见模态宿主（按 overlay_entries 叠放序去重）。
        let mut visible: Vec<u64> = Vec::new();
        for e in self.overlay_entries.iter() {
            let sid = e.source_id;
            if !visible.contains(&sid) && self.modal_host_is_visible(sid) {
                visible.push(sid);
            }
        }
        // 兜底：overlay_entries 可能因 churn 暂未含某可见宿主，直接扫主表按 id 升序补齐。
        let mut ids: Vec<u64> = self.widgets.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            if !visible.contains(&id) && self.modal_host_is_visible(id) {
                visible.push(id);
            }
        }
        // 2. 逐出栈里已不可见的帧（自顶向下 pop，归还最深关闭者的 opener）。
        let mut restored = false;
        while let Some(top) = self.modal_stack.last() {
            if visible.contains(&top.source_id) {
                break;
            }
            restored |= self.pop_modal_and_restore();
        }
        // 处理中间帧关闭（外层比内层先关的罕见情形）：清掉不在 visible 的残留帧（不归还，焦点已在上面处理）。
        self.modal_stack.retain(|f| visible.contains(&f.source_id));
        // 3. 依叠放序压入新可见宿主（尚未入栈者）。
        for id in visible {
            if !self.modal_stack.iter().any(|f| f.source_id == id) {
                let scope = self.collect_modal_scope(id);
                self.push_modal_frame_with_scope(id, scope);
            }
        }
        if restored {
            self.needs_full_render = true;
        }
    }

    /// M33·K4：从本视图源树快照 [`Self::focus_source`] 现算无障碍树（前序、纯结构投影）。
    /// 由门面 [`crate::common::global_api::query_accessibility_tree`] 消费。只读、不驱动任何平台桥。
    pub fn query_accessibility_tree(&self) -> Vec<crate::component::widget::a11y::A11yNode> {
        build_a11y_nodes(&self.focus_source)
    }
}

impl WidgetRegistry {
    pub fn new() -> Self {
        Self {
            widgets: HashMap::new(),
            dirty_widgets: HashSet::new(),
            attr_value_memo: HashMap::new(),
            reverse_bindings: HashMap::new(),
            dsl_index: HashMap::new(),
            select_just_collapsed: false,
            needs_full_render: false,
            overlay_entries: Vec::new(),
            overlay_changed: false,
            overlay_removed: false,
            overlay_dirty: false,
            skip_next_base_hover: false,
            dragging_widget_id: None,
            notification_entries: Vec::new(),
            notification_id_counter: 0,
            notification_dirty: false,
            window_width: 800.0,
            window_height: 600.0,
            anim_widget_ids: HashSet::new(),
            tickable_ids: HashSet::new(),
            pending_overlay_reregister: HashSet::new(),
            overlay_inner_sources: HashMap::new(),
            mouse_ids: RefCell::new(None),
            form_fields: HashMap::new(),
            form_item_ids: Vec::new(),
            form_initial_values: HashMap::new(),
            canvas_event_last_at: HashMap::new(),
            mouse_area_hover: None,
            global_keydown_widgets: HashSet::new(),
            global_keyup_widgets: HashSet::new(),
            global_shortcuts: Vec::new(),
            drag: crate::event::drag::DragCoordinator::new(),
            drag_last_target: None,
            draggable_ids: HashSet::new(),
            drop_target_ids: HashSet::new(),
            drag_ghost: None,
            drag_source_any: None,
            drag_insert_rect: None,
            drag_source_index: None,
            drag_source_owner: None,
            dnd_reorder_pending: None,
            layer_handles: HashMap::new(),
            dnd_layer_pending: None,
            cursor_shape: None,
            cursor_applied: None,
            base_tooltip_hover: None,
            widget_parents: HashMap::new(),
            stop_propagation_config: HashMap::new(),
            badge_mark_widget_ids: RefCell::new(Vec::new()),
            focus_source: Vec::new(),
            focused_id: None,
            modal_stack: Vec::new(),
            host_scope: None,
            last_press_host: None,
            // M26 状态机与隐式动画：声明表按宿主 id 分组、不随 clear() 清；active_tweens 随重建清空。
            visual_states: HashMap::new(),
            state_transitions: HashMap::new(),
            implicit_anims: HashMap::new(),
            state_base_values: HashMap::new(),
            active_state: HashMap::new(),
            active_tweens: Vec::new(),
            in_high_freq_round: false,
        }
    }

    /// M26：写入构建期摘除解析的状态机/隐式动画声明（`WidgetFactory::register_view_with_box` 调用）。
    /// 整表覆盖（同一 registry 重建时声明不变，但热重载可能改了 .ui ⇒ 以最新解析为准）；
    /// `active_state` 仅剔除已不再声明的宿主（保留仍存活宿主的上一态，避免 resize 后重复下发），
    /// `active_tweens` 不在此动（由 `clear`/`drop_widgets` 管）。
    pub fn set_state_declarations(&mut self, c: crate::app::state::CollectedStates) {
        self.visual_states = c.visual_states;
        self.state_transitions = c.transitions;
        self.implicit_anims = c.implicit;
        self.state_base_values = c.host_base;
        // 剪掉不再声明状态的宿主之上一激活态（仍声明者保留）。
        self.active_state.retain(|host, _| self.visual_states.contains_key(host));
    }

    // ============================= M26·运行期：状态重评估 + 补间承载 =============================

    /// 取宿主某属性的「当前值字符串」：`attr_value_memo`（同值短路表、天然当前值）优先，
    /// 未命中回落构建期捕获的基态字面量 `state_base_values[host][attr]`（`create_widget` 不走
    /// `set_widget_attr`、故未下发过的属性 memo 为空，必须靠基态兜底）。
    fn current_attr_str(&self, host: u64, attr: &str) -> Option<String> {
        if let Some(v) = self.attr_value_memo.get(&(host, attr.to_string())) {
            return Some(v.clone());
        }
        self.state_base_values
            .get(&host)
            .and_then(|m| m.get(attr))
            .cloned()
    }

    /// 解析补间两端：仅当 `attr` 的 kind 为可补间（数值 / 颜色）且 `from`/`to` 均解析成功、且**同型**
    /// （同为 `Num` 或同为 `Rgba`）时返回 `Some`；否则 `None` ⇒ 调用方落「立即赋值」不补间。
    /// 数值端点已剥离单位后缀（见 [`parse_tween_value`]），故 `400px` ↔ `200px` 之类可正常插值。
    fn tween_endpoints(&self, from_str: &str, to_str: &str, attr: &str) -> Option<(
        crate::component::widget::property_animation::TweenValue,
        crate::component::widget::property_animation::TweenValue,
    )> {
        use crate::component::widget::property_animation::{parse_tween_value, TweenValue};
        let kind = crate::catalog::guess_kind(attr);
        let from = parse_tween_value(kind, from_str)?;
        let to = parse_tween_value(kind, to_str)?;
        match (&from, &to) {
            (TweenValue::Num(_), TweenValue::Num(_)) | (TweenValue::Rgba(_), TweenValue::Rgba(_)) => {
                Some((from, to))
            }
            _ => None,
        }
    }

    /// 起一条补间入 `active_tweens`（`start_ms = 0` 表尚未锚定，由 `tick_loading_widgets` 首帧置当前时刻）。
    fn push_tween(
        &mut self,
        target: u64,
        attr: &str,
        from: crate::component::widget::property_animation::TweenValue,
        to: crate::component::widget::property_animation::TweenValue,
        duration_ms: u64,
        easing: crate::component::widget::property_animation::EasingCurve,
    ) {
        self.active_tweens.push(StateTween {
            target,
            attr: attr.to_string(),
            from,
            to,
            duration_ms,
            easing,
            start_ms: 0,
        });
    }

    /// 为某次属性写入尝试起隐式补间（V4：`set_widget_attr` 命中 `implicit_anims` 时调用）。
    /// 返回 `true` = 已起补间（调用方**不再立即写**）；`false` = 不该补间（高频轮 / 无隐式声明 /
    /// 非可补间属性 / 值未变），调用方照常立即写。
    /// 高频门（判据唯一、复用 M33 现成表）：`in_high_freq_round` 为真 ⇒ 一律落立即赋值。
    pub(crate) fn maybe_start_implicit_tween(&mut self, host: u64, attr: &str, to_str: &str) -> bool {
        if self.in_high_freq_round {
            return false;
        }
        // 命中宿主在该属性上声明的隐式动画（`property` 空 = 匹配任意）。
        let Some(def) = self
            .implicit_anims
            .get(&host)
            .and_then(|list| list.iter().find(|d| d.matches(attr)).cloned())
        else {
            return false;
        };
        let Some(from_str) = self.current_attr_str(host, attr) else {
            return false;
        };
        // 值未变 ⇒ 无补间必要（交调用方走 memo 同值短路）；逐字比较字符串，避免解析歧义。
        if from_str == to_str {
            return false;
        }
        match self.tween_endpoints(&from_str, to_str, attr) {
            Some((from, to)) => {
                self.push_tween(host, attr, from, to, def.duration_ms, def.easing);
                true
            }
            None => false,
        }
    }

    /// M26·V1/V2/V3：逐宿主重评估视觉状态、把跃变结果下发到宿主自身属性。
    ///
    /// - `eval`：**唯一求值器**桥接（其体即 `WidgetFactory::eval_binding_expr`），既求 `when` 条件、
    ///   也解析动态覆盖值（`{{...}}`）；注册表不自建第二求值器。
    /// - `is_bound`：判 `(host, attr)` 是否有 `{{}}` 绑定（V5 绑定优先），由调用侧从 `ViewInfo.attr_bindings` 快照提供。
    ///
    /// 流程：求首个 `when` 为真的状态（全假 ⇒ 基态 `None`）→ 与 `active_state[host]` 比对判跃变 →
    /// 对「旧态覆盖 ∪ 新态覆盖」的每个属性：V5 绑定赢则跳过；命中 `state_transitions` 且可补间且非高频
    /// ⇒ 起补间入 `active_tweens`（V2，不立即写）；否则经 `set_widget_attr` 立即赋值（V3，文本 / 未命中 / 高频）。
    /// 有任一写入 / 起补 ⇒ 返回 `true`（触发脏）。首次见到的宿主仅登记基线、不重复下发。
    pub fn reconcile_states(
        &mut self,
        eval: &mut dyn FnMut(&str) -> Option<String>,
        is_bound: &dyn Fn(u64, &str) -> bool,
    ) -> bool {
        use crate::app::state::VisualStateDef;
        let mut changed = false;
        let hosts: Vec<u64> = self.visual_states.keys().copied().collect();
        for host in hosts {
            // 克隆本宿主状态定义，结束对 `self` 的不可变借用后再下发。
            let states: Vec<VisualStateDef> =
                self.visual_states.get(&host).cloned().unwrap_or_default();
            // V1：求首个 `when` 为真的状态名；无 `when` / 全假 ⇒ 基态 `None`。
            let mut new_state: Option<String> = None;
            for sd in &states {
                if let Some(cond) = &sd.when {
                    if let Some(val) = eval(cond) {
                        if when_truthy(&val) {
                            new_state = Some(sd.name.clone());
                            break;
                        }
                    }
                }
            }
            let known = self.active_state.contains_key(&host);
            let old_state = self.active_state.get(&host).cloned().flatten();
            // 未跃变 ⇒ 跳过（稳态每轮回调不重复下发）。
            if known && new_state == old_state {
                continue;
            }
            // 首次登记基线：新态为基态 ⇒ 建件时 DSL 字面量已生效、无需下发。
            if !known {
                self.active_state.insert(host, new_state.clone());
                if new_state.is_none() {
                    continue;
                }
            }
            let old_for_apply: Option<String> = if known { old_state } else { None };

            // 下发属性集合 = 旧态覆盖 ∪ 新态覆盖（回基态时把旧态覆盖项复位到基态字面量）。
            let overrides_of = |name: &Option<String>| -> Vec<(String, String)> {
                match name {
                    Some(n) => states
                        .iter()
                        .find(|s| &s.name == n)
                        .map(|s| s.overrides.clone())
                        .unwrap_or_default(),
                    None => Vec::new(),
                }
            };
            let new_over = overrides_of(&new_state);
            let old_over = overrides_of(&old_for_apply);
            let mut attrs: Vec<String> = Vec::new();
            for (a, _) in &old_over {
                if !attrs.contains(a) {
                    attrs.push(a.clone());
                }
            }
            for (a, _) in &new_over {
                if !attrs.contains(a) {
                    attrs.push(a.clone());
                }
            }
            let transitions = self.state_transitions.get(&host).cloned().unwrap_or_default();

            for attr in attrs {
                // V5：绑定优先——该属性若有 `{{}}` 绑定 ⇒ 去重告警 + 跳过（绑定赢，状态让位）。
                if is_bound(host, &attr) {
                    warn_state_conflict_once(host, &attr);
                    continue;
                }
                // 目标值：新态覆盖则用新值；否则复位到基态字面量（旧态曾覆盖、新态不含此属性）。
                let target_str = match new_over.iter().find(|(a, _)| *a == attr) {
                    Some((_, v)) => Some(v.clone()),
                    None => self
                        .state_base_values
                        .get(&host)
                        .and_then(|m| m.get(&attr))
                        .cloned(),
                };
                let Some(target_str) = target_str else { continue };
                // 动态覆盖值（含 `{{}}`）经唯一求值器解析为字面量；解析失败 ⇒ 跳过该属性。
                let target_val = if target_str.contains("{{") {
                    match eval(&target_str) {
                        Some(s) => s,
                        None => continue,
                    }
                } else {
                    target_str
                };
                // from = 当前值（memo 优先，回落基态）。
                let from_str = self.current_attr_str(host, &attr).unwrap_or_else(|| target_val.clone());
                // V2：非高频 + 命中过渡 + 可补间 ⇒ 起补间（不立即写）。
                if !self.in_high_freq_round {
                    if let Some(t) =
                        transitions.iter().find(|t| t.matches(old_for_apply.as_deref(), new_state.as_deref(), &attr))
                    {
                        if let Some((from, to)) = self.tween_endpoints(&from_str, &target_val, &attr) {
                            self.push_tween(host, &attr, from, to, t.duration_ms, t.easing);
                            changed = true;
                            continue;
                        }
                    }
                }
                // V3：立即赋值（未命中过渡 / 非可补间 / 高频 / 文本内容）。
                self.set_widget_attr(host, &attr, &target_val);
                changed = true;
            }
            self.active_state.insert(host, new_state);
        }
        changed
    }

    pub fn set_reverse_bindings(&mut self, bindings: HashMap<u64, String>) {
        self.reverse_bindings = bindings;
    }

    /// 追加/合并一批反向绑定（widget_id -> 字段名），用于局部子树重建时
    /// 仅增量补充新子树的绑定，而不影响其它区域已有的绑定。
    pub fn extend_reverse_bindings(&mut self, extra: HashMap<u64, String>) {
        for (k, v) in extra {
            self.reverse_bindings.insert(k, v);
        }
    }

    /// 移除某组件集合相关的反向/脏/overlay 记录（用于局部子树销毁）。
    pub fn drop_widgets(&mut self, ids: &[u64]) {
        for id in ids {
            self.widgets.remove(id);
            self.dirty_widgets.remove(id);
            self.reverse_bindings.remove(id);
            self.anim_widget_ids.remove(id);
            self.tickable_ids.remove(id);
            self.overlay_entries.retain(|e| e.source_id != *id);
            self.overlay_inner_sources.remove(id);
        }
        // 绑定去重记忆表：随组件销毁剔除，避免残留 (id,attr) 无界增长。
        self.attr_value_memo.retain(|(wid, _), _| !ids.contains(wid));
        // id 索引同理：局部子树重建（update_region）会先 drop 旧件再建新件。
        self.dsl_index.retain(|_, wid| !ids.contains(wid));
        // 主树徽标收集表：剪掉本次销毁的徽标 id，避免 update_region 局部重建后残留旧标记
        // 被整页末尾统一合成重放（新徽标会在下一次整树渲染由 reset_badge_marks 重新收集）。
        self.badge_mark_widget_ids.borrow_mut().retain(|wid| !ids.contains(wid));
        // 组件集合变化，鼠标处理缓存失效
        self.mouse_ids = std::cell::RefCell::new(None);
        // 悬停/拖拽目标若已被销毁，重置状态机，避免残留 id 引用已失效组件
        if let Some(h) = self.mouse_area_hover {
            if !self.widgets.contains_key(&h) {
                self.mouse_area_hover = None;
            }
        }
        if let Some(d) = self.dragging_widget_id {
            if !self.widgets.contains_key(&d) {
                self.dragging_widget_id = None;
            }
        }
        // M15 A2：销毁的组件若登记为拖拽源/落点则移除；拖拽源被销毁时复位状态机，避免引用失效 id。
        for id in ids {
            self.draggable_ids.remove(id);
            self.drop_target_ids.remove(id);
            // M15·C3：把手随组件一同销毁，否则残留 id 会把无关拖放误识为换锚请求。
            self.layer_handles.remove(id);
            // M24·E1：局部子树销毁时同步剪掉其父链/阻断记录，避免冒泡检测命中已销毁件。
            self.widget_parents.remove(id);
            self.widget_parents.retain(|_, p| *p != *id);
            self.stop_propagation_config.remove(id);
        }
        if self.drag.source_id().map(|s| !self.widgets.contains_key(&s)).unwrap_or(false) {
            self.drag.reset();
            self.drag_last_target = None;
            self.drag_ghost = None;
            self.drag_source_any = None;
            self.drag_insert_rect = None;
            self.drag_source_index = None;
            self.drag_source_owner = None;
        }
    }

    pub fn set_window_size(&mut self, w: f32, h: f32) {
        self.window_width = w;
        self.window_height = h;
    }

    pub fn get_binding_field(&self, widget_id: u64) -> Option<&str> {
        self.reverse_bindings.get(&widget_id).map(|s| s.as_str())
    }

    /// 登记 DSL 字符串 `id:` → 主注册表 widget id（[`Self::with_widget_by_id`] 的写入端）。
    /// 空 id 忽略；同名 id 保留先登记者，避免后插入的子树抢占先声明的同名组件。
    pub fn register_dsl_id(&mut self, dsl_id: &str, widget_id: u64) {
        if dsl_id.is_empty() {
            return;
        }
        self.dsl_index.entry(dsl_id.to_string()).or_insert(widget_id);
    }

    /// 按 DSL 字符串 `id:` 解析主注册表中的组件（[`Self::with_widget_by_id`] 的读取端）。
    /// 未登记、或登记后组件已被销毁时返回 `None`。
    pub fn resolve_dsl_id(&self, dsl_id: &str) -> Option<(u64, WidgetPtr)> {
        if dsl_id.is_empty() {
            return None;
        }
        let widget_id = *self.dsl_index.get(dsl_id)?;
        self.widgets.get(&widget_id).map(|p| (widget_id, p.clone()))
    }

    /// M62·H22（advice §29-1）按 DSL 字符串 `id:` 解析**数值 widget id**（只做寻址，不取指针）。
    ///
    /// 为何要单开一条：回调路由表 `ViewInfo::callback_handlers` 的键是 `(数值 id, EventType)`，
    /// 而 `.ui` 里能写下来的只有字符串 `id:`。合成鼠标消息既然进不了框架输入路径（口径见
    /// `documents/ui_automation.md`），进程内注入就必须自己把这个串换成数值 id —— 以前这条
    /// 换算只存在于 [`Self::with_widget_by_id`] 的**改控件**路径里，拿不到 id 本身。
    ///
    /// 三档口径与 [`Self::with_widget_by_id`] 的寻址逐字一致（同一套 id、同一套下钻）：
    /// ① `dsl_index`（主表件，构建期按 `id:` 登记）→ ② 主表逐件比对 `Widget::dsl_id()`
    ///（索引未命中时的旧形态）→ ③ 宿主内部件（ScrollView 内容 / Tab 页 / Splitter 面板 /
    /// Dialog、Drawer、FloatLayout 内容区）。
    ///
    /// ③ 是本函数唯一的新逻辑：宿主交出的两份明细**形状不同** —— [`Widget::inner_dsl_entries`]
    /// 给 `(DSL id, 指针)`、[`Widget::child_widget_entries`] 给 `(数值 id, 指针)`，两者源自同一批
    /// 实例，故按**指针同一性**配对即得数值 id；本层配不上就逐子件递归（孙件的 id 由其直接宿主
    /// 交出，与容器自己下钻 `inner_dsl_entries` 的递归深度对称）。
    pub fn resolve_dsl_widget_id(&self, dsl_id: &str) -> Option<u64> {
        if dsl_id.is_empty() {
            return None;
        }
        if let Some((widget_id, _)) = self.resolve_dsl_id(dsl_id) {
            return Some(widget_id);
        }
        for (widget_id, ptr) in self.widgets.iter() {
            if let Ok(w) = ptr.lock() {
                if w.dsl_id() == dsl_id {
                    return Some(*widget_id);
                }
            }
        }
        for ptr in self.widgets.values() {
            if let Some(widget_id) = Self::dsl_widget_id_in_host(ptr, dsl_id) {
                return Some(widget_id);
            }
        }
        None
    }

    /// [`Self::resolve_dsl_widget_id`] 的第 ③ 档：在某个宿主的内部件里按 DSL id 求数值 id。
    ///
    /// 先取完两份明细**再出宿主锁**才去比配对下钻 —— 锁序铁律：不同时持有多把 widget 锁
    ///（与 [`Self::with_widget_by_id`] 的内部件分支同一写法）。指针比较本身不需要锁子件。
    fn dsl_widget_id_in_host(host: &WidgetPtr, dsl_id: &str) -> Option<u64> {
        let (named, owned) = match host.lock() {
            Ok(w) => (w.inner_dsl_entries(), w.child_widget_entries()),
            Err(_) => return None,
        };
        for (dsl, ptr) in &named {
            if dsl != dsl_id {
                continue;
            }
            // 同一实例才算配上：两份明细都是宿主自持的那批 Arc，不存在被克隆成第二份的情形。
            if let Some((widget_id, _)) = owned.iter().find(|(_, other)| Arc::ptr_eq(other, ptr)) {
                return Some(*widget_id);
            }
        }
        for (_, child) in &owned {
            if let Some(widget_id) = Self::dsl_widget_id_in_host(child, dsl_id) {
                return Some(widget_id);
            }
        }
        None
    }

    pub fn insert(&mut self, id: u64, widget: WidgetPtr) {
        // 检测是否为动画组件，记录到 anim_widget_ids 以优化 tick_loading_widgets
        if let Ok(w) = widget.lock() {
            let is_anim = w.as_any().downcast_ref::<crate::component::widget::loading::Loading>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::sprite_animation::SpriteAnimation>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::frame_animation::FrameAnimation>().is_some()
                // Timer 与 FrameAnimation 同构：非可视的 tick 驱动器。登记进本集合是为了让
                // 「运行期经 `running: {{flag}}` 绑定才启动」的定时器也能被 tick 扫到（insert
                // 时按 running 过滤会让后置启动的定时器永久无人驱动）；代价与 FrameAnimation 一致。
                || w.as_any().downcast_ref::<crate::component::widget::timer::Timer>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::property_animation::PropertyAnimation>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::path_animation::PathAnimation>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::behavior_animation::BehaviorAnimation>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::swipe_layout::SwipeLayout>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::video::Video>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::audio::Audio>().is_some();
            // Scene3D 仅在 3d feature 下存在（非 3d 构建组件类型已剔除）
            #[cfg(feature = "3d")]
            let is_anim = is_anim
                || w.as_any().downcast_ref::<crate::component::widget::scene3d::Scene3D>().is_some();
            if is_anim {
                self.anim_widget_ids.insert(id);
            }
            // M22·B 通道：组件自述需要逐帧驱动 → 收进 ticking 集合（一次虚调用，构建期成本）。
            if w.wants_tick() {
                self.tickable_ids.insert(id);
            }
        }
        self.widgets.insert(id, widget);
        // 组件集合变化，鼠标处理缓存失效（下次 handle_mouse_move 重建）
        *self.mouse_ids.borrow_mut() = None;
    }

    pub fn get(&self, id: u64) -> Option<WidgetPtr> {
        self.widgets.get(&id).cloned()
    }

    pub fn remove(&mut self, id: u64) -> Option<WidgetPtr> {
        let removed = self.widgets.remove(&id);
        if removed.is_some() {
            // id 索引与组件集合同生共死：留着会指向已销毁组件的旧 id。
            self.dsl_index.retain(|_, wid| *wid != id);
            // M24·E1：父链与阻断配置同样随组件销毁剔除——既删本件作为子/父的记录，也删其阻断声明。
            self.widget_parents.remove(&id);
            self.widget_parents.retain(|_, p| *p != id);
            self.stop_propagation_config.remove(&id);
        }
        removed
    }

    pub fn clear(&mut self) {
        self.widgets.clear();
        self.dirty_widgets.clear();
        self.reverse_bindings.clear();
        // id 索引必须随整树清空：整树重建（resize/热重载/布局重排）后新实例会重新登记，
        // 残留旧条目会让 with_widget_by_id 命中旧视图的已销毁组件。
        self.dsl_index.clear();
        self.attr_value_memo.clear();
        self.tickable_ids.clear();
        self.overlay_entries.clear();
        self.mouse_ids = RefCell::new(None);
        self.mouse_area_hover = None;
        self.base_tooltip_hover = None;
        self.dragging_widget_id = None;
        self.drag.reset();
        self.drag_last_target = None;
        self.draggable_ids.clear();
        self.drop_target_ids.clear();
        self.drag_ghost = None;
        self.drag_source_any = None;
        self.drag_insert_rect = None;
        self.drag_source_index = None;
        self.drag_source_owner = None;
        self.dnd_reorder_pending = None;
        // M24·E1：父链由构建期主递归重放，运行期阻断配置随之复位（整树重建 = 新实例，
        // 与 dsl_index/tickable_ids 同口径清空，避免残留 id 引用已销毁组件）。
        self.widget_parents.clear();
        self.stop_propagation_config.clear();
        // 主树徽标收集表随整树清空复位：残留 id 指向旧实例（get 落空虽无害，但会无界增长）。
        self.badge_mark_widget_ids.borrow_mut().clear();
        // M26：在途补间随整树重建清空（旧补间目标已失效）；⚠ 状态声明表 visual_states/
        // state_transitions/implicit_anims/state_base_values/active_state **故意不清**——resize/热重载传入
        // 的 view_info.components 已不含结构标签、不会重跑 collect，若在此抹除则重建后声明永久丢失。
        self.active_tweens.clear();
        self.in_high_freq_round = false;
    }

    /// 返回需要处理鼠标移动的 widget id 列表（懒计算并缓存）。
    ///
    /// 仅包含实现了 hover/拖拽/点击等鼠标逻辑的组件类型，过滤掉 Image/Divider 等
    /// 不参与鼠标事件的组件。`handle_mouse_move` 用此列表替代对全部 `self.widgets` 的遍历，
    /// 显著降低每次鼠标移动时的遍历与 downcast 开销（从 O(全部widget) 降到 O(可交互widget)）。
    fn mouse_handled_ids(&self) -> Vec<u64> {
        if let Some(ids) = &*self.mouse_ids.borrow() {
            return ids.clone();
        }
        let mut ids = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                let any = w.as_any();
                if any.downcast_ref::<crate::component::widget::input::Input>().is_some()
                    || any.downcast_ref::<crate::component::widget::textarea::TextArea>().is_some()
                    || any.downcast_ref::<crate::component::widget::rich_text::RichEditor>().is_some()
                    || any.downcast_ref::<crate::component::widget::slider::Slider>().is_some()
                    || any.downcast_ref::<crate::component::widget::splitter::Splitter>().is_some()
                    || any.downcast_ref::<crate::component::widget::calendar::Calendar>().is_some()
                    || any.downcast_ref::<crate::component::widget::carousel::Carousel>().is_some()
                    || any.downcast_ref::<crate::component::widget::date_picker::DatePicker>().is_some()
                    || any.downcast_ref::<crate::component::widget::color_picker::ColorPicker>().is_some()
                    || any.downcast_ref::<crate::component::widget::cascader::Cascader>().is_some()
                    || any.downcast_ref::<crate::component::widget::tree_select::TreeSelect>().is_some()
                    || any.downcast_ref::<crate::component::widget::collapse::Collapse>().is_some()
                    || any.downcast_ref::<crate::component::widget::button::Button>().is_some()
                    || any.downcast_ref::<crate::component::widget::link::Link>().is_some()
                    || any.downcast_ref::<crate::component::widget::label::Label>().is_some()
                    || any.downcast_ref::<crate::component::widget::check_box::CheckBox>().is_some()
                    || any.downcast_ref::<crate::component::widget::switch::Switch>().is_some()
                    || any.downcast_ref::<crate::component::widget::select::Select>().is_some()
                    || any.downcast_ref::<crate::component::widget::radio::RadioGroup>().is_some()
                    || any.downcast_ref::<crate::component::widget::list::List>().is_some()
                    || any.downcast_ref::<crate::component::widget::tree::Tree>().is_some()
                    || any.downcast_ref::<crate::component::widget::table::Table>().is_some()
                    || any.downcast_ref::<crate::component::widget::tab::TabControl>().is_some()
                    || any.downcast_ref::<crate::component::widget::scrollview::ScrollView>().is_some()
                    || any.downcast_ref::<crate::component::widget::pagination::Pagination>().is_some()
                    || any.downcast_ref::<crate::component::widget::badge::Badge>().is_some()
                    || any.downcast_ref::<crate::component::widget::dialog::Dialog>().is_some()
                    || any.downcast_ref::<crate::component::widget::drawer::Drawer>().is_some()
                    || any.downcast_ref::<crate::component::widget::float_layout::FloatLayout>().is_some()
                    || any.downcast_ref::<crate::component::widget::popup::Popup>().is_some()
                    || any.downcast_ref::<crate::component::widget::tooltip::Tooltip>().is_some()
                    // M22·B4③：能力位兜底——内置臂一个都不匹配的组件（应用侧经 B 通道注册的
                    // 自定义组件即此类）只要自述可交互，就同样进入 hover 处理集合，
                    // 由循环末尾的通用 on_mouse_hover 出口收到悬停跃变。
                    || w.is_interactive()
                {
                    ids.push(*id);
                }
            }
        }
        *self.mouse_ids.borrow_mut() = Some(ids.clone());
        ids
    }

    pub fn contains(&self, id: u64) -> bool {
        self.widgets.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.widgets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.widgets.is_empty()
    }

    pub fn mark_dirty(&mut self, id: u64) {
        self.dirty_widgets.insert(id);
    }

    /// 清空 `{{}}` 绑定去重记忆表：整树重建后组件实例是全新的，需让重建尾部的绑定重放
    /// 对每条绑定都「视作首次」下发并标脏，配合本路径末尾的 `request_full_render` 保证像素正确。
    pub fn clear_binding_memo(&mut self) {
        self.attr_value_memo.clear();
    }

    /// 只读查询：这条 `{{}}` 绑定的**本次值**是否与上次下发的值逐字相同（M25·A0 的计数判据）。
    ///
    /// 为什么要开这个口子而不是让调用方自己再记一份「上次值」：判据必须与
    /// [`Self::set_widget_attr`] 里「值不变不标脏」的 memo **同源**，否则仪表报的
    /// `replay_skipped` 和真实的短路行为会漂移（A0 的全部意义就是回答「B 组值不值得做」，
    /// 一个会漂移的下界等于没有下界）。
    ///
    /// ⚠ 仅供记账调用，且只在 `HYGUI_PERF` 门内使用：key 含 `String`，查询本身要分配一次，
    /// 门外的热路径绝不该付这笔钱（调用方负责门控）。能力位类属性（`draggable` /
    /// `stop-propagation` 等）在 `set_widget_attr` 里提前 return、不写 memo ⇒ 本函数恒回
    /// `false`，即「每次都算真下发」——与它们的实际行为一致。
    pub fn is_binding_value_unchanged(&self, id: u64, attr_name: &str, value: &str) -> bool {
        self.attr_value_memo
            .get(&(id, attr_name.to_string()))
            .map(|prev| prev == value)
            .unwrap_or(false)
    }

    // ===== M24·E1（Option C 真父链冒泡 + stop-propagation 检测）=====

    /// 构建期登记「子件 → 直接父容器」的单向父链（`parent == child` 自环忽略，防误登记成环）。
    /// 仅主递归落入本表的件调用；宿主内部件不走此路径（其冒泡仍由宿主 `take_pending_events` 承担）。
    pub fn set_parent(&mut self, child: u64, parent: u64) {
        if child != parent {
            self.widget_parents.insert(child, parent);
        }
    }

    /// 取某件的直接父容器 id（无父链返回 `None`）。
    pub fn parent_of(&self, child: u64) -> Option<u64> {
        self.widget_parents.get(&child).copied()
    }

    /// 某件某事件类型是否被配置为「命中后不再上抛父链」——DSL（E2）与 global_api（E3）双通道
    /// 折叠到这里的唯一判定，冒泡检测只读本方法，杜绝两套口径漂移。
    pub fn is_stop_configured(&self, widget_id: u64, event_type: EventType) -> bool {
        self.stop_propagation_config
            .get(&widget_id)
            .map(|cfg| cfg.blocks(event_type))
            .unwrap_or(false)
    }

    /// 登记某件的冒泡阻断范围（E3 `set_widget_stop_propagation` / E2 DSL 的落点）。
    /// `events` 为 `None` = 阻断全部可冒泡事件（`StopPropagation::All`）；
    /// `Some(list)` = 仅阻断列出的事件类型。反复调用 = 覆盖（与「动态版 DSL 属性、可覆盖」一致）。
    pub fn mark_widget_stop(&mut self, widget_id: u64, events: Option<Vec<EventType>>) {
        let cfg = match events {
            None => StopPropagation::All,
            Some(list) => StopPropagation::Events(list.into_iter().collect()),
        };
        self.stop_propagation_config.insert(widget_id, cfg);
    }

    /// 撤销某件的冒泡阻断配置（E3 `clear_widget_stop_propagation`），回到「照旧上抛父链」。
    pub fn clear_widget_stop(&mut self, widget_id: u64) {
        self.stop_propagation_config.remove(&widget_id);
    }

    /// 是否参与父链冒泡的事件类型（离散交互事件族）。
    ///
    /// 只放行「点击/选中/取值」这类「内层动作可能连带触发外层同型回调」的事件；
    /// 指针移动/悬停/滚轮/键盘等高频或语义上不该冒泡的派发原样保留。后续如需扩族，改这一处即可。
    fn is_bubbling_event(event_type: EventType) -> bool {
        matches!(
            event_type,
            EventType::Click
                | EventType::DoubleClick
                | EventType::ContextMenu
                | EventType::Change
                | EventType::Input
                | EventType::Select
        )
    }

    /// M24·E1 冒泡检测核心：把一次命中产出的事件按父链**自内向外**补齐祖先同型事件，供上层
    /// 派发。规则：
    /// - 仅对 [`is_bubbling_event`](Self::is_bubbling_event) 族且件确在本表（有父链可走）者补祖先事件；
    /// - 走到某一层，若该层事件带 `stop_propagation`（运行期 `stop_current_propagation` 置位）
    ///   或其源件按 [`is_stop_configured`](Self::is_stop_configured) 配了阻断 ⇒ **到此为止，不再上抛更外层**；
    /// - 合成的祖先事件不带 value ⇒ 未注册该回调的祖先在派发时判 Miss、无副作用，向后兼容；
    /// - 输出顺序保持「每个来源的链：子 → 父 → 祖父」，派发循环据此天然实现「内层先处理、可阻断外层」。
    /// 非冒泡族事件原样透传。祖先 id 不在本表也照常合成（派发端按 (id,type) 查路由，命中才跑）。
    pub fn bubble_events(&self, events: Vec<Event>) -> Vec<Event> {
        // 无父链 ⇒ 无嵌套可冒泡，快速短路（绝大多数扁平页面走这条，零开销、零行为变化）。
        if self.widget_parents.is_empty() {
            return events;
        }
        let mut out = Vec::with_capacity(events.len());
        for ev in events {
            if !Self::is_bubbling_event(ev.event_type) || !self.widget_parents.contains_key(&ev.widget_id) {
                out.push(ev);
                continue;
            }
            // 源件已配阻断 ⇒ 只发自身、不上抛（emit 本件事件后即停）。
            let source_stops = self.is_stop_configured(ev.widget_id, ev.event_type);
            out.push(ev.clone());
            if source_stops || ev.stop_propagation {
                continue;
            }
            // 自内向外走父链，逐层合成同型祖先事件；某层配了阻断则该层仍发、但不再更外层。
            let mut node = ev.widget_id;
            let mut guard = std::collections::HashSet::new();
            guard.insert(node);
            while let Some(parent) = self.widget_parents.get(&node).copied() {
                if !guard.insert(parent) {
                    break; // 环保护
                }
                out.push(Event::new(ev.event_type, parent));
                if self.is_stop_configured(parent, ev.event_type) {
                    break;
                }
                node = parent;
            }
        }
        out
    }

    /// 设置指定 widget 的属性值（用于 {{}} 绑定），并标记为脏
    pub fn set_widget_attr(&mut self, id: u64, attr_name: &str, value: &str) {
        // M15 A3 运行期双路径：`draggable`/`drop-target` 是注册表级 DnD 能力位（不属组件字段），
        // 在此拦截并写入能力集合（供 `{{field}}` 绑定驱动），不下发给组件（组件 set_attr 对其无感）。
        match attr_name {
            "draggable" => {
                self.set_draggable(id, matches!(value.trim(), "true" | "1" | "on"));
                return;
            }
            "drop-target" => {
                self.set_drop_target(id, matches!(value.trim(), "true" | "1" | "on"));
                return;
            }
            // M15·C3 常驻层把手（运行期 `{{}}` 双路径）：值为目标层 ui_name，空串 = 取消登记。
            "layer-dock" => {
                self.set_layer_handle(id, value, crate::ui::persistent_layer::LayerHandleMode::Move);
                return;
            }
            "layer-strip" => {
                self.set_layer_handle(id, value, crate::ui::persistent_layer::LayerHandleMode::Resize);
                return;
            }
            // M24·E2 运行期双路径：`stop-propagation` 也是注册表级能力位（不属组件字段），
            // `{{block}}` 绑定回灌经此折叠进与 DSL 字面量 / `global_api::set_widget_stop_propagation`
            // **同一份** `stop_propagation_config`（判据唯一）。真值/`all`/`*`/事件名列表 ⇒ 开阻断；
            // `false`/`0`/`off`/空 ⇒ 撤销（回到照旧冒泡）；其余无法识别取值保守撤销，绝不误阻断。
            // 依 ReadMe §11.3「静态 + 运行期两处都接」铁律，与 draggable/drop-target 同族处理。
            "stop-propagation" => {
                let t = value.trim();
                if t.is_empty()
                    || t.eq_ignore_ascii_case("false")
                    || t == "0"
                    || t.eq_ignore_ascii_case("off")
                {
                    self.clear_widget_stop(id);
                } else if let Some(events) = crate::ui::widget_factory::parse_stop_propagation_str(t) {
                    self.mark_widget_stop(id, events);
                } else {
                    self.clear_widget_stop(id);
                }
                return;
            }
            _ => {}
        }
        // M26·V4 隐式动画拦截：宿主自身经 `set_widget_attr` 写入「已声明 `ImplicitAnimation` 且可补间」
        // 的属性、且非高频轮 ⇒ 起补间入 `active_tweens`、**不立即写**（值未变 / 非可补间 / 无声明
        // ⇒ 返回 false、照常立即写）。仅对进主表的宿主生效（穿透内部件的兵底路径不参与隐式补间）。
        if self.widgets.contains_key(&id) && self.maybe_start_implicit_tween(id, attr_name, value) {
            return;
        }
        if let Some(widget_ptr) = self.widgets.get(&id) {
            let mut float_visible: Option<bool> = None;
            let mut speed_dial_visible: Option<bool> = None;
            if let Ok(mut w) = widget_ptr.lock() {
                // Label 绑定文本「发生变化」→ 强制一次全量渲染：
                // Label 的增量自擦除依赖 prev_bg_w 与 get_text_width_font 测量宽度，二者在
                // 「同字数但像素宽变窄」（如「心房颤动」→「T波改变」，T 为窄 ASCII）、整树重建归零、
                // overlay 快照 restore_background 直接贴回旧像素、测量与实际字形存在细微差等路径下
                // 都可能让擦除条带覆盖不到旧文字的尾部 → 残影（超出部分或与新文字重合的部分）。
                // 全量渲染会 clear 整帧 + 重画父工具条白色背景 + 重绘标签，彻底杜绝任何残留。
                // 仅在「文本实际变化」时触发：绑定重放时值未变则不触发，避免无谓每帧全量重绘。
                let text_changed = attr_name == "text"
                    && w.as_any()
                        .downcast_ref::<crate::component::widget::label::Label>()
                        .map(|l| l.text != value)
                        .unwrap_or(false);
                // 泛化「值不变不标脏」到所有组件所有属性（详见 attr_value_memo 字段注释）：
                // 与上次下发的值逐字相同 → 像素沿用上一帧即可，本帧不登记脏，避免绑定重放把
                // 未变组件塞进脏集合导致 render_dirty_window 空短路失效、每帧强制 present。
                let memo_key = (id, attr_name.to_string());
                let attr_unchanged = self
                    .attr_value_memo
                    .get(&memo_key)
                    .map(|prev| prev == value)
                    .unwrap_or(false);
                w.set_attr(attr_name, value);
                self.attr_value_memo.insert(memo_key, value.to_string());
                if !attr_unchanged {
                    self.dirty_widgets.insert(id);
                }
                if text_changed {
                    self.needs_full_render = true;
                }
                // FloatLayout/SpeedDial `{{visible}}` 绑定：记录目标显隐，锁释放后再切换（避免二次加锁死锁）。
                // 两者都只在**状态跃变**时才动作：本函数会在每次事件回调后被整体重放一遍，
                // 而 show/hide 内部置 needs_full_render，无条件调用会让每帧都退化成整屏重合成。
                // 两者的 set_attr 均不识别 visible，故锁内读到的 is_visible 就是切换前的真实态。
                if attr_name == "visible" {
                    let target = matches!(value.trim(), "true" | "1" | "on");
                    if let Some(fl) =
                        w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>()
                    {
                        if fl.is_visible != target {
                            float_visible = Some(target);
                        }
                    } else if let Some(sd) =
                        w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>()
                    {
                        // SpeedDial 的显隐本质是「常驻 Overlay 的注册/注销」，只有注册表能代发
                        // （组件自身不持有 overlay 容器），故与 FloatLayout 同在此拦截。
                        if sd.is_visible != target {
                            speed_dial_visible = Some(target);
                        }
                    }
                }
            }
            if let Some(vis) = float_visible {
                if vis {
                    self.show_float_layout(id);
                } else {
                    self.hide_float_layout(id);
                }
            }
            if let Some(vis) = speed_dial_visible {
                if vis {
                    self.show_speed_dial(id);
                } else {
                    self.hide_speed_dial(id);
                }
            }
            return;
        }
        // 兜底：id 可能是 ScrollView 内部缓存组件（或其 Badge 子组件），
        // 这些组件不在顶层 widgets 中，经 ScrollView 穿透设置并登记局部重绘
        //
        // 内部件穿透的「值不变只下发不标脏」去重（详见 attr_value_memo 字段注释）：
        // 绑定重放每帧都会把页内件的 {{}} 属性整体重推一遍。此处**照常下发最新值**（不提前
        // return，绝不与模型脱节），仅当本次值与上次「不同」时才把容器标脏 + 置全屏。
        // 若不去重，Splitter/Tab 页内件每帧重放都会 dirty 容器 + needs_full_render=true →
        // 编辑器视图每帧强制一次 2560×1680 全屏 present（实测 present≈32ms 钉死 UI 线程，
        // 表现为「打开工程后卡死、项目树点不开」）。
        //
        // 关键安全点：页内交互控件（Tree/Tab/Table…）自身在顶层 widgets 中注册，其点击/展开
        // 后的重绘由 `handle_mouse_click` 里各自的 `dirty_widgets.insert + needs_full_render`
        // 独立触发（见 Tree 分支），**不依赖**本处的重放标脏；故本处按值去重不会让展开结果画不出来。
        let inner_memo_key = (id, attr_name.to_string());
        let inner_changed = self
            .attr_value_memo
            .get(&inner_memo_key)
            .map(|prev| prev != value)
            .unwrap_or(true);
        self.attr_value_memo.insert(inner_memo_key, value.to_string());
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.set_inner_widget_attr(id, attr_name, value) {
                        // 内部子组件重绘由该 ScrollView 的渲染路径驱动，需把容器本身登记为脏
                        if inner_changed {
                            self.dirty_widgets.insert(*sid);
                        }
                        return;
                    }
                }
                // Splitter：S1 兜底——id 可能是其面板内部子件（不进主注册表），穿透设置并标脏容器
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.set_inner_widget_attr(id, attr_name, value) {
                        // M21·E6：下钻已兼及 Splitter→Tab 页内件——页内件不在脏区体系内，
                        // 需整帧重绘才能刷新其像素（与下方顶层 Tab 分支同处理）。
                        if inner_changed {
                            self.dirty_widgets.insert(*sid);
                            self.needs_full_render = true;
                        }
                        return;
                    }
                }
                // Tab：M15·C2 兜底——id 可能是其页内容子件（编辑区容器化后的页内 Code 等，
                // 不进主注册表），经当前页优先下钻穿透设属性；页内子件不在脏区体系内（见
                // collect_dirty 侧注释），需整帧重绘才能刷新其像素。
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if tab.set_inner_widget_attr(id, attr_name, value) {
                        if inner_changed {
                            self.dirty_widgets.insert(*sid);
                            self.needs_full_render = true;
                        }
                        return;
                    }
                }
                // Dialog：id 可能是其内容子组件（不进主注册表），穿透设置并重注册 Overlay 刷新面板
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    if dialog.set_inner_widget_attr(id, attr_name, value) {
                        if inner_changed {
                            self.pending_overlay_reregister.insert(*sid);
                        }
                        return;
                    }
                }
                // Drawer：同 Dialog，id 可能是其内容子组件，穿透设置并重注册 Overlay 刷新面板
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    if drawer.set_inner_widget_attr(id, attr_name, value) {
                        if inner_changed {
                            self.pending_overlay_reregister.insert(*sid);
                        }
                        return;
                    }
                }
                // FloatLayout：同 Dialog，id 可能是其内容子组件，穿透设置并重注册 Overlay 刷新面板
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    if fl.set_inner_widget_attr(id, attr_name, value) {
                        if inner_changed {
                            self.pending_overlay_reregister.insert(*sid);
                        }
                        return;
                    }
                }
                // Badge：M25·V3 实机补口——**直接放在页面上**（不在 ScrollView 内）的 Badge，其内容
                // 子件同样由宿主内部创建并持有（`content_widgets`、不进主注册表），登记侧
                // （`register_badge_inner_bindings`）一直按子件 id 收着 `{{}}`/表达式绑定，但此前本兜底
                // 循环**没有 Badge 分支**：`Badge::set_child_attr` 全仓唯一调用点在
                // `ScrollView::set_inner_widget_attr` 里（只覆盖「嵌在 ScrollView 内的 Badge」）。于是
                // 顶层 Badge 的内层绑定「登记了却永不下发」，内层文本恒停在构建期初值（实机表现为
                // 内层 Label 只画出空文本），且因不走主注册表而毫无 WARN 日志——静默缺口。
                // Badge 本体在主注册表内、其 `render` 连内容子件一起画，故与 ScrollView 同侧：仅需把
                // 宿主登记为脏，不必 Overlay 重注册。
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                    if badge.set_child_attr(id, attr_name, value) {
                        if inner_changed {
                            self.dirty_widgets.insert(*sid);
                            // 内层文本变短时的残影防护：与上面顶层 Label 的 `text_changed → 全量帧`同一条
                            // 铁律（子件底色多为继承而来、不自铺清除条带，增量重绘擦不掉旧字形尾部）。
                            if attr_name == "text" {
                                self.needs_full_render = true;
                            }
                        }
                        return;
                    }
                }
            }
        }
    }

    /// 标记脏 widget 并设置需要全量渲染
    ///
    /// 适用于展开/收起等会改变组件可见行数的操作，
    /// 增量渲染无法清除旧内容，必须全量重绘。
    pub fn mark_dirty_full(&mut self, id: u64) {
        self.dirty_widgets.insert(id);
        self.needs_full_render = true;
    }

    /// 请求下一帧走全量渲染路径（clear + render_tree + present）。
    /// 用于整树重建后：所有控件实例均为全新对象，其内部增量防残影状态（如 Label::prev_bg_w）
    /// 被清零，而持久 pixmap 仍留着重建前的旧像素。若紧接着走增量渲染，只有脏控件被重绘、
    /// 父容器背景不刷新 → 动态文本（如 ecg_status）变短后旧长文字的尾部残留无法被擦除。
    /// 故重建后必须强制一次全量渲染，由父容器背景刷净整帧再重绘各控件。
    pub fn request_full_render(&mut self) {
        self.needs_full_render = true;
    }

    // ========== Form 表单校验编排 ==========

    /// 注册一个 FormItem 与其字段控件的关联，并快照字段初始值（供 resetFields 还原）。
    /// 在 build_widgets_recursive 处理 FormItem 时调用。
    /// 当前视图是否包含需要校验的表单字段
    pub fn has_form(&self) -> bool {
        !self.form_fields.is_empty()
    }

    pub fn register_form_item(&mut self, form_item_id: u64, field_id: u64) {
        self.form_fields.insert(field_id, form_item_id);
        if !self.form_item_ids.contains(&form_item_id) {
            self.form_item_ids.push(form_item_id);
        }
        let init = Self::read_widget_value(&self.widgets, field_id).unwrap_or_default();
        self.form_initial_values.insert(field_id, init);
    }

    /// 读取字段控件当前值（支持 Input/TextArea/Select/CheckBox/Switch）
    fn read_widget_value(widgets: &HashMap<u64, WidgetPtr>, id: u64) -> Option<String> {
        let ptr = widgets.get(&id).cloned()?;
        let w = ptr.lock().ok()?;
        if let Some(i) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
            return Some(i.text.clone());
        }
        if let Some(t) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
            return Some(t.text.clone());
        }
        if let Some(s) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
            return Some(s.get_selected_value_string());
        }
        if let Some(c) = w.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
            return Some(if c.checked { "true".to_string() } else { String::new() });
        }
        if let Some(s) = w.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
            return Some(if s.checked { "true".to_string() } else { String::new() });
        }
        None
    }

    /// 写回字段控件值（resetFields 用），支持 Input/TextArea/CheckBox/Switch
    fn write_widget_value(widgets: &HashMap<u64, WidgetPtr>, id: u64, value: &str) {
        if let Some(ptr) = widgets.get(&id).cloned() {
            if let Ok(mut w) = ptr.lock() {
                if let Some(i) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    i.set_text(value);
                    return;
                }
                if let Some(t) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    t.set_text(value);
                    return;
                }
                if let Some(c) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                    c.checked = value == "true";
                    return;
                }
                if let Some(s) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                    s.checked = value == "true";
                    return;
                }
            }
        }
    }

    /// 对单个字段执行校验：读取字段值 → 交给其 FormItem 校验 → 写回错误并标脏。
    /// 返回 (是否通过, 错误消息, prop)
    fn validate_single_field(&mut self, field_id: u64) -> (bool, String, String) {
        let form_item_id = match self.form_fields.get(&field_id).copied() {
            Some(f) => f,
            None => return (true, String::new(), String::new()),
        };
        let value = Self::read_widget_value(&self.widgets, field_id).unwrap_or_default();
        let mut ok = true;
        let mut message = String::new();
        let mut prop = String::new();
        if let Some(ptr) = self.widgets.get(&form_item_id).cloned() {
            if let Ok(mut w) = ptr.lock() {
                if let Some(fi) = w.as_any_mut().downcast_mut::<crate::component::widget::form::FormItem>() {
                    prop = fi.prop.clone();
                    fi.error = fi.validate(&value);
                    if let Some(m) = &fi.error {
                        ok = false;
                        message = m.clone();
                    }
                }
            }
            self.dirty_widgets.insert(form_item_id);
        }
        (ok, message, prop)
    }

    /// 在事件批次产出后调用：对其中 Blur/Change 命中的表单字段执行自动校验，
    /// 并为每个被校验字段追加一条 @validate 事件（value=是否通过, item_data=prop, old_value=错误消息）。
    pub fn run_form_validation(&mut self, events: &mut Vec<Event>) {
        if self.form_fields.is_empty() {
            return;
        }
        let mut targets: Vec<u64> = Vec::new();
        {
            let ff = &self.form_fields;
            for e in events.iter() {
                if (e.event_type == EventType::Blur || e.event_type == EventType::Change)
                    && ff.contains_key(&e.widget_id)
                {
                    targets.push(e.widget_id);
                }
            }
        }
        for field_id in targets {
            let form_item_id = self.form_fields[&field_id];
            let (ok, message, prop) = self.validate_single_field(field_id);
            events.push(
                Event::new(EventType::Validate, form_item_id)
                    .with_value(ok)
                    .with_item_data(prop)
                    .with_old_value(message),
            );
        }
    }

    /// 校验所有表单字段（提交时调用）；返回整体是否通过
    pub fn validate_all_forms(&mut self) -> bool {
        let fields: Vec<u64> = self.form_fields.keys().copied().collect();
        let mut all_ok = true;
        for field_id in fields {
            let (ok, _, _) = self.validate_single_field(field_id);
            if !ok {
                all_ok = false;
            }
        }
        self.needs_full_render = true;
        all_ok
    }

    /// 重置所有字段到初始值并清除错误（resetFields）
    pub fn reset_all_form_fields(&mut self) {
        let entries: Vec<(u64, u64)> = self.form_fields.iter().map(|(f, i)| (*f, *i)).collect();
        for (field_id, form_item_id) in entries {
            if let Some(init) = self.form_initial_values.get(&field_id).cloned() {
                Self::write_widget_value(&self.widgets, field_id, &init);
            }
            self.dirty_widgets.insert(field_id);
            if let Some(ptr) = self.widgets.get(&form_item_id).cloned() {
                if let Ok(mut w) = ptr.lock() {
                    if let Some(fi) = w.as_any_mut().downcast_mut::<crate::component::widget::form::FormItem>() {
                        fi.clear_error();
                    }
                }
                self.dirty_widgets.insert(form_item_id);
            }
        }
        self.needs_full_render = true;
    }

    /// 清除所有校验提示（clearValidate），不改动字段值
    pub fn clear_all_form_validate(&mut self) {
        let items: Vec<u64> = self.form_item_ids.clone();
        for form_item_id in items {
            if let Some(ptr) = self.widgets.get(&form_item_id).cloned() {
                if let Ok(mut w) = ptr.lock() {
                    if let Some(fi) = w.as_any_mut().downcast_mut::<crate::component::widget::form::FormItem>() {
                        fi.clear_error();
                    }
                }
                self.dirty_widgets.insert(form_item_id);
            }
        }
        self.needs_full_render = true;
    }

    pub fn clear_dirty(&mut self) {
        self.dirty_widgets.clear();
        self.select_just_collapsed = false;
        self.needs_full_render = false;
        self.overlay_changed = false;
        self.overlay_removed = false;
        self.overlay_dirty = false;
        self.notification_dirty = false;
        // skip_next_base_hover 不在这里重置，需要在 handle_mouse_move 中消费
    }

    pub fn get_dirty_widgets(&self) -> &HashSet<u64> {
        &self.dirty_widgets
    }

    /// 已注册组件总数（性能诊断用：与脏组件数对照给 `dirty=n/total` 附加指标）。
    pub fn widget_count(&self) -> usize {
        self.widgets.len()
    }

    pub fn needs_full_render(&self) -> bool {
        self.needs_full_render
    }

    pub fn set_needs_full_render(&mut self, value: bool) {
        self.needs_full_render = value;
    }

    // ========== Overlay 层管理 ==========

    /// 注册 Overlay 条目
    ///
    /// 弹框/下拉等内容展开时调用，将弹出内容注册到 Overlay 层。
    /// 如果该 source_id 已有 Overlay 条目，先移除旧的再添加新的。
    pub fn register_overlay(&mut self, entry: OverlayEntry) {
        // 移除同 source_id 的旧条目
        self.overlay_entries.retain(|e| e.source_id != entry.source_id);
        self.overlay_entries.push(entry);
        self.overlay_changed = true;
    }

    /// 注销指定源组件的 Overlay 条目
    ///
    /// 弹框/下拉等内容收起时调用。
    pub fn unregister_overlay(&mut self, source_id: u64) {
        let before = self.overlay_entries.len();
        self.overlay_entries.retain(|e| e.source_id != source_id);
        if self.overlay_entries.len() != before {
            self.overlay_changed = true;
            self.overlay_removed = true;
            self.skip_next_base_hover = true;
        }
    }

    /// 是否存在任何 Overlay 条目
    pub fn has_overlay(&self) -> bool {
        !self.overlay_entries.is_empty()
    }

    /// Overlay 源是否为 Tooltip（悬停穿透）。
    ///
    /// Tooltip 气泡由鼠标悬停驱动：不能参与鼠标移动的 Overlay 短路
    /// （否则气泡存在时基础层收不到移动事件，离开目标区后永远无法注销），
    /// 也不应拦截基础层点击（气泡对点击穿透，click_fn 恒返回 false）。
    fn is_tooltip_overlay(&self, source_id: u64) -> bool {
        match self.resolve_overlay_source(source_id) {
            Some(w) => match w.lock() {
                Ok(g) => g
                    .as_any()
                    .downcast_ref::<crate::component::widget::tooltip::Tooltip>()
                    .is_some(),
                Err(_) => false,
            },
            None => false,
        }
    }

    /// 是否存在非 Tooltip 的 Overlay（鼠标移动 hover 短路判定用）
    ///
    /// 装饰型 Overlay（零面积 bounds，见 [`is_decorative_overlay_bounds`]）同样不算遮挡：
    /// 它只是画在最上层的无交互图形，若按「有 Overlay」短路，基础层将收不到 mousemove/mousedrag
    /// ——设计器选中框一出现就会拖不动组件、悬停也没了高亮。
    fn has_blocking_overlay(&self) -> bool {
        self.overlay_entries
            .iter()
            .any(|e| !self.is_tooltip_overlay(e.source_id) && !is_decorative_overlay_bounds(e.bounds) && !self.is_scope_host(e.source_id))
    }

    /// 解析 Overlay 源组件指针：先查顶层 widgets，再查 ScrollView 内部 Select 映射。
    fn resolve_overlay_source(&self, source_id: u64) -> Option<WidgetPtr> {
        self.widgets.get(&source_id).cloned()
            .or_else(|| self.overlay_inner_sources.get(&source_id).cloned())
    }

    // ========== M34·H2 浮层宿主内容子件作用域（临时主表化）==========
    //
    // 一句话：一次事件派发期间，把 Dialog/Drawer 的内容子件**换进** `widgets`，跑完再换回。
    // 子件坐标已是窗口绝对坐标，所以通用链（那条件了 35+ 组件的 downcast 大海）原样就能
    // 点亮/滚动/拖拽/悬停/键盘地服务它们，也能让子件自己的下拉面板正常注册 Overlay。
    // 不新增任何「第四份分发代码」，也不会踩到 ScrollView/Tab/Splitter 的既有链路。

    /// 当前是否处于某个宿主的内容子件作用域内。
    #[inline]
    fn scope_active(&self) -> bool {
        self.host_scope.is_some()
    }

    /// 给定 Overlay 源是否为「当前作用域正在主表化的宿主自身」。
    ///
    /// 作用域内宿主自身的 Overlay 条目必须对**命中判定与遮挡判定都透明**，否则：
    /// - `overlay_hit_test` 恒返回宿主 id → 走 Overlay 分支 → 在 `return events` 处早退，子件通用链永远进不去；
    /// - Drawer 的 bounds 恒为全窗 → `click_in_overlay_bounds` 必真 → 在硬门处无条件早退。
    /// 宿主的 chrome（✕ / 遮罩关闭 / 标题栏拖拽）不受影响：那些点不落在子件矩形内，根本不会进入作用域。
    #[inline]
    fn is_scope_host(&self, source_id: u64) -> bool {
        match &self.host_scope {
            Some(s) => s.host_id == source_id,
            None => false,
        }
    }

    /// 内层 Overlay 源（容器缓存、不在主表的展开件）扫描出口。
    ///
    /// **作用域内恒空**：抽屉里按下另一个子件时，基础层 ScrollView 里展开着的下拉不该
    /// 抢走这次点击（各 finder 命中即 `return`，会把子件事件整个吞掉）；而本作用域自己的
    /// 子件此刻已在主表里，被 finder 的第一段扫到，无遗漏。
    fn inner_overlay_sources(&self) -> Box<dyn Iterator<Item = (&u64, &WidgetPtr)> + '_> {
        if self.scope_active() {
            Box::new(std::iter::empty())
        } else {
            Box::new(self.overlay_inner_sources.iter())
        }
    }

    /// 找出 `(x,y)` 处应进入作用域的浮层宿主：按 Overlay 叠放序**自顶向下**取第一个
    /// 命中为真的宿主（后注册的浮层在更上层，优先于下层抽屉）。
    /// `content = true` 按「子件矩形」判定（按下/双击），`false` 按「面板矩形」（滚轮/悬停）。
    fn scope_host_at(&self, x: f32, y: f32, content: bool) -> Option<u64> {
        for entry in self.overlay_entries.iter().rev() {
            let sid = entry.source_id;
            let Some(ptr) = self.resolve_overlay_source(sid) else {
                continue;
            };
            let Ok(w) = ptr.lock() else {
                continue;
            };
            // 非宿主（Select 下拉/Popup/Tooltip 等）交出空子件表，直接跳过
            if w.host_content_children().is_empty() {
                continue;
            }
            let hit = if content {
                w.host_content_hit(x, y)
            } else {
                w.host_panel_contains(x, y)
            };
            if hit {
                return Some(sid);
            }
        }
        None
    }

    /// 键盘/IME 事件应进入哪个宿主的作用域：中心焦点指针指向某宿主的**内容子件**时返回该宿主 id。
    ///
    /// 兜底：`focused_id` 已被上一轮清成 `None`、但子件自身仍持文本焦点
    /// （`ime_mode_of_widget != 0` 即「正在光标闪烁的可编辑件」）时同样入作用域，
    /// 避免「点进抽屉输入框后打不出字」这种只能靠真机才能发现的问题。
    /// 焦点在主表件或容器内部件（ScrollView/Tab 页内，自有下钻链）时返回 `None`。
    fn focused_host_id(&self) -> Option<u64> {
        let fid = self.focused_id;
        if let Some(id) = fid {
            if self.widgets.contains_key(&id) || self.overlay_inner_sources.contains_key(&id) {
                return None;
            }
        }
        for (id, wptr) in self.widgets.iter() {
            if !self.modal_host_is_visible(*id) {
                continue;
            }
            let Ok(w) = wptr.lock() else {
                continue;
            };
            let children = w.host_content_children();
            if children.is_empty() {
                continue;
            }
            if let Some(target) = fid {
                if children.iter().any(|(cid, _)| *cid == target) {
                    return Some(*id);
                }
                continue;
            }
            for (_, cptr) in &children {
                let focused = cptr
                    .lock()
                    .map(|cw| ime_mode_of_widget(&**cw) != 0)
                    .unwrap_or(false);
                if focused {
                    return Some(*id);
                }
            }
        }
        None
    }

    /// 把宿主的内容子件**临时换入**主注册表。
    /// 返回 `false` = 未进入（已在作用域内 / 宿主不在主表 / 无内容子件），调用方照常跑原始派发。
    fn begin_host_scope(&mut self, host_id: u64) -> bool {
        if self.host_scope.is_some() {
            return false;
        }
        let Some(host_ptr) = self.widgets.get(&host_id).cloned() else {
            return false;
        };
        let children: Vec<(u64, WidgetPtr)> = match host_ptr.lock() {
            Ok(w) => w.host_content_children(),
            Err(_) => return false,
        };
        if children.is_empty() {
            return false;
        }
        let mut child_ids = HashSet::with_capacity(children.len());
        let mut table: HashMap<u64, WidgetPtr> = HashMap::with_capacity(children.len() + 1);
        // 宿主自身留在表内：Overlay 重注册、可见性 reconcile、模态栈同步都按主表查它
        table.insert(host_id, host_ptr);
        for (cid, ptr) in children {
            child_ids.insert(cid);
            table.insert(cid, ptr);
        }
        let saved = std::mem::replace(&mut self.widgets, table);
        self.host_scope = Some(HostScopeState {
            host_id,
            child_ids,
            saved_widgets: saved,
        });
        true
    }

    /// 结束作用域：换回真实主表，并把本轮临时件的状态变化折算为宿主 Overlay 重绘 + 浮层源迁移。
    fn end_host_scope(&mut self) {
        let Some(state) = self.host_scope.take() else {
            return;
        };
        let HostScopeState { host_id, child_ids, saved_widgets } = state;
        // 换回前摘出临时件指针（换回后主表里就查不到了）
        let children: Vec<(u64, WidgetPtr)> = child_ids
            .iter()
            .filter_map(|id| self.widgets.get(id).map(|ptr| (*id, std::sync::Arc::clone(ptr))))
            .collect();
        let mut child_dirty = false;
        for id in child_ids.iter() {
            if self.dirty_widgets.remove(id) {
                child_dirty = true;
            }
        }
        self.widgets = saved_widgets;
        if child_dirty {
            // 子件像素只由宿主 Overlay 的 render_fn 现读现画：`dirty_widgets` 里的子件 id 在真实主表
            // 查不到、根本画不出来（无害但无效），改为置 overlay_dirty 重绘那一层即可（不重注册，避免条目抖动）。
            self.overlay_dirty = true;
        }
        let host_alive = self.modal_host_is_visible(host_id);
        for (id, ptr) in &children {
            let entry_present = self.overlay_entries.iter().any(|e| e.source_id == *id);
            if entry_present && host_alive {
                // 子件展开的下拉/日期面板：离开主表后仍需被 finder 解析 → 迁入内层源映射
                self.overlay_inner_sources.insert(*id, std::sync::Arc::clone(ptr));
            } else {
                // 本轮收起（或宿主已关）：清掉内层源；收起路径里的 `unregister_overlay` 已由通用链做过
                self.overlay_inner_sources.remove(id);
                if entry_present {
                    self.unregister_overlay(*id);
                }
            }
            if !host_alive && self.focused_id == Some(*id) {
                self.focused_id = None;
            }
        }
        // 焦点指针回填：通用链可能只写了子件自身的 `is_focused`（如 Tab 遍历之外的鼠标聚焦），
        // 而 `focused_id` 因换表回滚为空 → 后续打字/按键无从定位宿主。
        if self.focused_id.is_none() {
            for (id, ptr) in &children {
                let focused = ptr
                    .lock()
                    .map(|cw| ime_mode_of_widget(&**cw) != 0)
                    .unwrap_or(false);
                if focused {
                    self.focused_id = Some(*id);
                    break;
                }
            }
        }
    }

    /// 按 id 解析组件指针：主表 → 内层 Overlay 源 → 浮层宿主内容子件（三层兵底）。
    /// 供焦点态回填、焦点环绘制这类「拿着 id 就要到件」的旁路使用：子件作用域结束后
    /// `focused_id` 仍可能指向抽屉里的 Input，而此刻它既不在主表也不在内层源表。
    fn resolve_widget_by_id(&self, id: u64) -> Option<WidgetPtr> {
        if let Some(ptr) = self.widgets.get(&id) {
            return Some(std::sync::Arc::clone(ptr));
        }
        if let Some(ptr) = self.overlay_inner_sources.get(&id) {
            return Some(std::sync::Arc::clone(ptr));
        }
        for wptr in self.widgets.values() {
            let Ok(w) = wptr.lock() else {
                continue;
            };
            for (cid, cptr) in w.host_content_children() {
                if cid == id {
                    return Some(cptr);
                }
            }
        }
        None
    }

    /// 注销某浮层宿主**内容子件**留下的全部浮层痕迹（展开的下拉面板 + 内层源映射 + 残留脏/焦点）。
    fn purge_host_child_overlays(&mut self, host_id: u64) {
        let Some(host) = self.resolve_overlay_source(host_id) else {
            return;
        };
        let child_ids: Vec<u64> = match host.lock() {
            Ok(w) => w.host_content_children().into_iter().map(|(id, _)| id).collect(),
            Err(_) => return,
        };
        if child_ids.is_empty() {
            return;
        }
        let mut removed = false;
        for id in &child_ids {
            if self.overlay_entries.iter().any(|e| e.source_id == *id) {
                self.unregister_overlay(*id);
                removed = true;
            }
            self.overlay_inner_sources.remove(id);
            self.dirty_widgets.remove(id);
            if self.focused_id == Some(*id) {
                self.focused_id = None;
            }
        }
        if removed {
            self.needs_full_render = true;
        }
    }

    /// M34·H3 孤儿浮层自愈：宿主已不可见时，其子件展开的下拉会永久留在 Overlay 层并吃掉点击。
    ///
    /// 为什么需要它：Dialog/Drawer 的 `visible: {{字段}}` 绑定走 `set_widget_attr` 的**兵底穿透**
    /// （只拦 FloatLayout/SpeedDial），既不经 `show_drawer` 也不经 `hide_drawer`，于是「绑定直接置
    /// is_visible=false」的关闭路径不会注销任何 Overlay——上一轮在抽屉里展开的下拉就成了孤儿。
    /// 改为在每次按下入口清理一遍（宿主数量极少，成本可忽略），不依赖任何单一关闭入口。
    fn gc_orphan_host_overlays(&mut self) {
        let hosts: Vec<u64> = self
            .widgets
            .iter()
            .filter_map(|(id, wptr)| {
                let Ok(w) = wptr.lock() else {
                    return None;
                };
                if w.host_content_children().is_empty() {
                    None
                } else {
                    Some(*id)
                }
            })
            .collect();
        for hid in hosts {
            if !self.modal_host_is_visible(hid) {
                self.purge_host_child_overlays(hid);
            }
        }
    }

    /// 当前是否有**任何**展开的下拉/日期/颜色/级联/菜单面板（主表 + 内层源）。
    /// Escape 键据此决定「先收面板」还是「关宿主」（面板开着时 Escape 不该穿透去关抽屉）。
    fn any_expanded_popup_panel(&self) -> bool {
        self.find_expanded_select().is_some()
            || self.find_expanded_date_picker().is_some()
            || self.find_expanded_pagination().is_some()
            || self.find_open_color_picker().is_some()
            || self.find_open_cascader().is_some()
            || self.find_open_tree_select().is_some()
            || self.find_expanded_menu_bar().is_some()
    }

    /// 查找当前展开的 Select（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_select(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if select.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if select.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        None
    }

    /// 收集所有处于展开态的可搜索 Select：顶层注册表 + 容器内部。
    ///
    /// ScrollView 等容器缓存的 Select **不在** `widgets` 中，只在展开时经
    /// `overlay_inner_sources` 登记一份指针。键盘处理若只扫顶层 `widgets`，
    /// 「Select 写在片段/ScrollView 里」这一最常见写法在展开后打字毫无反应、
    /// 下拉也不过滤。返回 (组件 id, 指针)，id 即事件源（内部件为模板 id）。
    fn expanded_filterable_selects(&self) -> Vec<(u64, WidgetPtr)> {
        let mut out: Vec<(u64, WidgetPtr)> = Vec::new();
        for (id, ptr) in self.widgets.iter().chain(self.inner_overlay_sources()) {
            let hit = if let Ok(w) = ptr.lock() {
                w.as_any()
                    .downcast_ref::<crate::component::widget::select::Select>()
                    .map(|s| s.is_expanded && s.is_filterable)
                    .unwrap_or(false)
            } else {
                false
            };
            if hit {
                out.push((*id, std::sync::Arc::clone(ptr)));
            }
        }
        out
    }

    /// 标脏展开态 Select 所在宿主：顶层件直接进 `dirty_widgets`；容器内部件（其 id 不在
    /// `widgets` 里，直接塞 `dirty_widgets` 画不出来）改为标脏缓存它的那个 ScrollView。
    fn mark_select_host_dirty(&mut self, id: u64, target: &WidgetPtr) {
        if self.widgets.contains_key(&id) {
            self.dirty_widgets.insert(id);
            return;
        }
        let mut host: Option<u64> = None;
        for (sid, widget) in self.widgets.iter() {
            let hit = if let Ok(mut w) = widget.lock() {
                w.as_any_mut()
                    .downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    .map(|s| s.mark_inner_dirty(target))
                    .unwrap_or(false)
            } else {
                false
            };
            if hit {
                host = Some(*sid);
                break;
            }
        }
        if let Some(sid) = host {
            self.dirty_widgets.insert(sid);
        }
    }

    /// 查找当前展开的 DatePicker（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_date_picker(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(dp) = w.as_any().downcast_ref::<crate::component::widget::date_picker::DatePicker>() {
                    if dp.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock() {
                if let Some(dp) = w.as_any().downcast_ref::<crate::component::widget::date_picker::DatePicker>() {
                    if dp.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        None
    }

    /// 查找当前展开的每页条数下拉（Pagination，含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_pagination(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(pg) = w.as_any().downcast_ref::<crate::component::widget::pagination::Pagination>() {
                    if pg.is_size_expanded() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock() {
                if let Some(pg) = w.as_any().downcast_ref::<crate::component::widget::pagination::Pagination>() {
                    if pg.is_size_expanded() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        None
    }

    /// 查找当前展开的 ColorPicker（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_open_color_picker(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(cp) = w.as_any().downcast_ref::<crate::component::widget::color_picker::ColorPicker>() {
                    if cp.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock() {
                if let Some(cp) = w.as_any().downcast_ref::<crate::component::widget::color_picker::ColorPicker>() {
                    if cp.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        None
    }

    /// 查找当前展开的 Cascader（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_open_cascader(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(ca) = w.as_any().downcast_ref::<crate::component::widget::cascader::Cascader>() {
                    if ca.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock() {
                if let Some(ca) = w.as_any().downcast_ref::<crate::component::widget::cascader::Cascader>() {
                    if ca.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        None
    }

    /// 查找当前展开的 TreeSelect（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_open_tree_select(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(ts) = w.as_any().downcast_ref::<crate::component::widget::tree_select::TreeSelect>() {
                    if ts.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock() {
                if let Some(ts) = w.as_any().downcast_ref::<crate::component::widget::tree_select::TreeSelect>() {
                    if ts.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        None
    }

    /// 查找当前展开的 MenuBar（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_menu_bar(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(mb) = w.as_any().downcast_ref::<crate::component::widget::menu_bar::MenuBar>() {
                    if mb.is_open() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock() {
                if let Some(mb) = w.as_any().downcast_ref::<crate::component::widget::menu_bar::MenuBar>() {
                    if mb.is_open() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        None
    }

    /// 查找当前展开的 SpeedDial（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_speed_dial(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(sd) = w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>() {
                    if sd.is_open() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock() {
                if let Some(sd) = w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>() {
                    if sd.is_open() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
                }
            }
        }
        None
    }

    /// 标记 overlay 层需要重绘（不触发基础层重绘）
    pub fn mark_overlay_dirty(&mut self) {
        self.overlay_dirty = true;
    }

    /// overlay 层是否需要重绘
    pub fn is_overlay_dirty(&self) -> bool {
        self.overlay_dirty
    }

    /// 通知层是否需要重绘（淡出动画等）
    pub fn is_notification_dirty(&self) -> bool {
        self.notification_dirty
    }

    /// 是否注册了动画组件（Loading/SpriteAnimation/FrameAnimation/PropertyAnimation）
    /// 用于 LoadingTick 在无动画时跳过锁与遍历，避免空转
    pub fn has_animation_widgets(&self) -> bool {
        if !self.anim_widget_ids.is_empty() {
            return true;
        }
        // M26：在途状态过渡 / 隐式动画补间需逐帧推进（否则 `tick_loading_widgets` 不会被调用、
        // 补间卡在首帧）。无可视动画件但仍有 tween 在跑时，靠本门保持 `LoadingTick` 节拍。
        if !self.active_tweens.is_empty() {
            return true;
        }
        // ScrollView 内部可能含有 Loading / 不确定态 Progress，这些子组件不在顶层
        // anim_widget_ids 中；若不检查，LoadingTick 会直接跳过、内部动画不会旋转。
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.has_animation() {
                        return true;
                    }
                }
                // 顶层 List 的滚动渐进/惯性动画在跑时需保持逐帧驱动（与 SV 同一惯例）。
                if let Some(list) = w.as_any().downcast_ref::<crate::component::widget::list::List>() {
                    if list.scroll_anim_active() {
                        return true;
                    }
                }
                // M21·E6：Splitter 面板子件（Path A 展平）同样不进 anim_widget_ids，
                // 面板内 FrameAnimation/Loading 需下钻判定，否则 LoadingTick 直接跳过、
                // on_frame_tick 永不触发（设计器设备轮询/流水线全挂）。
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    if splitter.has_animation() {
                        return true;
                    }
                }
                // 顶层 Tree/Table/TextArea/RichEditor 同理（与 SV/List 同一惯例）。
                if let Some(tree) = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>() {
                    if tree.scroll_anim_active() {
                        return true;
                    }
                }
                if let Some(table) = w.as_any().downcast_ref::<crate::component::widget::table::Table>() {
                    if table.scroll_anim_active() {
                        return true;
                    }
                }
                if let Some(ta) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    if ta.scroll_anim_active() {
                        return true;
                    }
                }
                if let Some(re) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    if re.scroll_anim_active() {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 是否有组件声明需要逐帧驱动（M22·B 通道）。
    /// `LoadingTick` 据此跳过锁与遍历，避免无 ticking 组件时 30fps 空转。
    pub fn has_tickable_widgets(&self) -> bool {
        !self.tickable_ids.is_empty()
    }

    /// 驱动全部覆写 [`Widget::tick`] 的组件（含 B 通道自定义组件）。
    ///
    /// 与 `tick_loading_widgets` 的区别：后者按具体内置类型 downcast（应用侧类型无从参与），
    /// 本方法只走 [`Widget`] trait 上的通用钩子，**无需知道组件具体类型**。返回 `true` 表示
    /// 至少一个组件状态变化并已标脏，调用方据此触发一次增量重绘。
    pub fn tick_tickable_widgets(&mut self) -> bool {
        if self.tickable_ids.is_empty() {
            return false;
        }
        let now_ms = crate::common::time_compat::SystemTime::now()
            .duration_since(crate::common::time_compat::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let ids: Vec<u64> = self.tickable_ids.iter().copied().collect();
        let mut changed = false;
        for id in ids {
            let Some(widget) = self.widgets.get(&id) else {
                // 组件已随子树重建消失：从集合剔除，免后续空转
                self.tickable_ids.remove(&id);
                continue;
            };
            if let Ok(mut w) = widget.lock() {
                if w.tick(now_ms) {
                    self.dirty_widgets.insert(id);
                    changed = true;
                }
            }
            // 锁被占（正在渲染/事件处理）：本帧跳过，下一帧自然补上，不阻塞循环
        }
        changed
    }

    /// 驱动 Loading、SpriteAnimation 和 FrameAnimation 的动画
    /// 返回 (has_anim, events)：has_anim 表示是否有动画组件，events 为动画触发的事件
    /// 优化：只遍历 anim_widget_ids 中的组件，避免遍历所有 widgets
    pub fn tick_loading_widgets(&mut self) -> (bool, Vec<crate::event::event::Event>) {
        let now_ms = crate::common::time_compat::SystemTime::now()
            .duration_since(crate::common::time_compat::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        let mut has_anim = false;
        let mut events = Vec::new();

        // 收集 PropertyAnimation 的属性变更（延迟应用，避免借用冲突）
        // (target_ui_name, entity_name, property, value, anim_id, just_finished, on_finished)
        let mut prop_changes: Vec<(String, Option<String>, crate::component::widget::property_animation::AnimatableProperty, f32, u64, bool, Option<String>)> = Vec::new();

        // BehaviorAnimation 任意数值属性目标（Custom）：(target_ui_name, 属性名, 值)，延迟经 Widget::set_attr 应用
        let mut ba_custom_changes: Vec<(String, String, f32)> = Vec::new();

        // 只遍历动画组件，避免遍历所有 widgets
        let anim_ids: Vec<u64> = self.anim_widget_ids.iter().copied().collect();
        for id in anim_ids {
            if let Some(widget) = self.widgets.get(&id) {
                if let Ok(mut w) = widget.lock() {
                    if let Some(loading) = w.as_any_mut().downcast_mut::<crate::component::widget::loading::Loading>() {
                        loading.tick();
                        has_anim = true;
                        self.dirty_widgets.insert(id);
                    }
                    if let Some(anim) = w.as_any_mut().downcast_mut::<crate::component::widget::sprite_animation::SpriteAnimation>() {
                        if anim.tick(now_ms) {
                            has_anim = true;
                            self.dirty_widgets.insert(id);
                        } else if anim.is_playing() {
                            has_anim = true;
                        }
                    }
                    if let Some(fa) = w.as_any_mut().downcast_mut::<crate::component::widget::frame_animation::FrameAnimation>() {
                        if fa.tick() {
                            has_anim = true;
                            // FrameAnimation 是非可视组件（render() 空实现），它本身不产生任何像素，
                            // 绝不能把「自己」登记进脏集合——否则一个 `running: true` 的帧驱动器（设计器
                            // 用它做设备/logcat 保活轮询）会让脏集合每帧恒非空，render_dirty_window 的
                            // 「脏集合空 + 无全屏标志即早退」短路永久失效，于是每帧都强制 present（vsync
                            // 全幅提交，桌面软高分下约 32ms/帧），UI 线程被钉死在满负荷重绘，鼠标事件排队
                            // 体感「卡死」。它的视觉副作用全部来自 @triggered 回调去 dirty 真正的目标控件：
                            // 回调改了字段 → 目标控件入脏集合 → 本帧正常重绘；回调没改任何东西 → 脏集合为空
                            // → render_dirty_window 早退，不再空刷。故此处只发事件、不自标脏。
                            if fa.on_triggered.is_some() {
                                let event = crate::event::event::Event::new(
                                    crate::event::event::EventType::Triggered,
                                    id,
                                ).with_value(fa.current_frame as f64);
                                events.push(event);
                            }
                        } else if fa.is_running() {
                            has_anim = true;
                        }
                    }
                    // Timer：到点即冒泡 @triggered（value = 累计触发次数）。与 FrameAnimation 同款
                    // **绝不把自己登记进脏集合**：它 render() 空实现、不产生像素，一旦自身入脏，
                    // 「脏集合空即早退」的短路就永久失效，整窗会被钉在每帧 present 上。真正的像素变化
                    // 由 @triggered 回调去 dirty 目标控件产生；running 期间只置 has_anim 保住节拍。
                    if let Some(tm) = w.as_any_mut().downcast_mut::<crate::component::widget::timer::Timer>() {
                        if tm.tick(now_ms) {
                            has_anim = true;
                            if tm.on_triggered.is_some() {
                                let event = crate::event::event::Event::new(
                                    crate::event::event::EventType::Triggered,
                                    id,
                                ).with_value(tm.fire_count() as f64);
                                events.push(event);
                            }
                        } else if tm.is_running() {
                            has_anim = true;
                        }
                    }
                    if let Some(pa) = w.as_any_mut().downcast_mut::<crate::component::widget::property_animation::PropertyAnimation>() {
                        let was_running = pa.is_running();
                        if pa.tick(now_ms) {
                            has_anim = true;
                            self.dirty_widgets.insert(id);
                            // 收集属性变更
                            if let Some(ref target) = pa.target {
                                prop_changes.push((
                                    target.clone(),
                                    pa.entity.clone(),
                                    pa.property,
                                    pa.current_value,
                                    id,
                                    false,
                                    None,
                                ));
                            }
                        }
                        if pa.is_running() {
                            has_anim = true;
                        }
                        // 检查动画是否刚完成
                        if was_running && pa.is_finished() {
                            if let Some(ref handler) = pa.on_finished {
                                prop_changes.push((
                                    String::new(), // 不需要应用属性
                                    None,
                                    pa.property,
                                    pa.current_value,
                                    id,
                                    true,
                                    Some(handler.clone()),
                                ));
                            }
                        }
                    }
                    // M10·PathAnimation：沿路径位置驱动
                    if let Some(pa) = w.as_any_mut().downcast_mut::<crate::component::widget::path_animation::PathAnimation>() {
                        let was_running = pa.is_running();
                        if pa.tick(now_ms) {
                            has_anim = true;
                            self.dirty_widgets.insert(id);
                            if let Some(ref target) = pa.target {
                                for (prop, val) in pa.current_changes() {
                                    prop_changes.push((
                                        target.clone(),
                                        None,
                                        prop,
                                        val,
                                        id,
                                        false,
                                        None,
                                    ));
                                }
                            }
                        }
                        if pa.is_running() {
                            has_anim = true;
                        }
                        if was_running && pa.is_finished() {
                            if let Some(ref handler) = pa.on_finished {
                                prop_changes.push((
                                    String::new(),
                                    None,
                                    crate::component::widget::property_animation::AnimatableProperty::PathPositionX,
                                    0.0,
                                    id,
                                    true,
                                    Some(handler.clone()),
                                ));
                            }
                        }
                    }
                    // M10·SwipeLayout：回弹/展开动画帧驱动（Snapping 态下逐帧插值偏移）
                    if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>() {
                        if swipe.is_animating() {
                            has_anim = true;
                            if swipe.tick(now_ms) {
                                self.dirty_widgets.insert(id);
                            }
                        }
                    }
                    // M10·BehaviorAnimation：每帧轮询驱动源采集量→区间映射+缓动→写回目标属性。
                    // 仅当映射结果较上次变化时才推送 prop_changes（避免无谓标脏/全量重绘）。
                    if let Some(ba) = w.as_any_mut().downcast_mut::<crate::component::widget::behavior_animation::BehaviorAnimation>() {
                        has_anim = true;
                        let src_name = ba.source.clone();
                        let tgt_name = ba.target.clone();
                        let sp = ba.source_property;
                        let tp = ba.target_property.clone();
                        if let (Some(src_name), Some(tgt_name)) = (src_name, tgt_name) {
                            // 采集驱动控件当前值（源控件锁独立于当前 ba 的 w，不冲突）
                            let src_val_opt: Option<f32> = self.get_widget_id_by_binding(&src_name)
                                .and_then(|sid| self.widgets.get(&sid).cloned())
                                .and_then(|sw| sw.lock().ok().map(|guard| crate::component::widget::behavior_animation::read_source_value(&**guard, sp)));
                            if let Some(src_val) = src_val_opt {
                                let new_val = ba.resolve(src_val);
                                if ba.needs_apply(new_val) {
                                    ba.last_target_value = new_val;
                                    // 几何/透明度目标沿用 AnimatableProperty 通路；任意数值属性走 set_attr 通路
                                    match tp {
                                        crate::component::widget::behavior_animation::TargetProperty::Custom(name) => {
                                            ba_custom_changes.push((tgt_name, name, new_val));
                                        }
                                        other => {
                                            let prop = match other {
                                                crate::component::widget::behavior_animation::TargetProperty::X => crate::component::widget::property_animation::AnimatableProperty::X,
                                                crate::component::widget::behavior_animation::TargetProperty::Y => crate::component::widget::property_animation::AnimatableProperty::Y,
                                                crate::component::widget::behavior_animation::TargetProperty::Width => crate::component::widget::property_animation::AnimatableProperty::Width,
                                                crate::component::widget::behavior_animation::TargetProperty::Height => crate::component::widget::property_animation::AnimatableProperty::Height,
                                                crate::component::widget::behavior_animation::TargetProperty::Opacity => crate::component::widget::property_animation::AnimatableProperty::Opacity,
                                                crate::component::widget::behavior_animation::TargetProperty::Custom(_) => unreachable!(),
                                            };
                                            prop_changes.push((tgt_name, None, prop, new_val, id, false, None));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    // Video：读取最新帧驱动重绘，派发 @time/@ended
                    if let Some(video) = w.as_any_mut().downcast_mut::<crate::component::widget::video::Video>() {
                        has_anim = true;
                        let info = video.tick();
                        if info.frame_changed {
                            self.dirty_widgets.insert(id);
                        }
                        if video.has_time_cb {
                            let e = crate::event::event::Event::new(
                                crate::event::event::EventType::Time,
                                id,
                            ).with_value(info.position_secs);
                            events.push(e);
                        }
                        if info.ended_edge && video.has_ended_cb {
                            let e = crate::event::event::Event::new(
                                crate::event::event::EventType::Ended,
                                id,
                            ).with_value(info.position_secs);
                            events.push(e);
                        }
                    }
                    // Audio：检测进度与结束，派发 @time/@ended
                    if let Some(audio) = w.as_any_mut().downcast_mut::<crate::component::widget::audio::Audio>() {
                        has_anim = true;
                        let info = audio.tick();
                        if audio.has_time_cb {
                            let e = crate::event::event::Event::new(
                                crate::event::event::EventType::Time,
                                id,
                            ).with_value(info.position_secs);
                            events.push(e);
                        }
                        if info.ended_edge && audio.has_ended_cb {
                            let e = crate::event::event::Event::new(
                                crate::event::event::EventType::Ended,
                                id,
                            ).with_value(info.position_secs);
                            events.push(e);
                        }
                    }
                    // Scene3D：自动旋转动画驱动（仅 3d feature，组件类型非 3d 构建不存在）
                    #[cfg(feature = "3d")]
                    if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                        if s3d.auto_rotate {
                            s3d.tick();
                            has_anim = true;
                            self.dirty_widgets.insert(id);
                        }
                    }
                }
            }
        }

        // 应用 PropertyAnimation 的属性变更到目标控件
        for (target_name, entity_name, property, value, anim_id, just_finished, on_finished) in &prop_changes {
            // M8·E1：`entity_name` 仅在 3d 构建下参与 Scene3D 实体变换旁路；
            // 非 3d 时不消费，以下 cfg 提醒编译器保持无告警。
            #[cfg(not(feature = "3d"))]
            let _ = entity_name;
            if !just_finished {
                // 查找目标控件并应用属性
                if let Some(target_id) = self.get_widget_id_by_binding(target_name) {
                    if target_id != *anim_id {
                        if let Some(target_widget) = self.widgets.get(&target_id) {
                            if let Ok(mut tw) = target_widget.lock() {
                                // M8·E1：Scene3D 实体变换旁路——直接写入实体字段，
                                // 不走 set_position/set_size（Widget 几何 API），也不需 anim_rects
                                // 覆盖（Scene3D render 每帧从 entities 重新采集，下帧自然推新视口）。
                                #[cfg(feature = "3d")]
                                if property.is_entity3d() {
                                    if let Some(s3d) = tw
                                        .as_any_mut()
                                        .downcast_mut::<crate::component::widget::scene3d::Scene3D>()
                                    {
                                        s3d.apply_entity3d_transform(
                                            entity_name.as_deref(),
                                            *property,
                                            *value,
                                        );
                                        drop(tw);
                                        self.dirty_widgets.insert(target_id);
                                    }
                                    continue;
                                }
                                match property {
                                    crate::component::widget::property_animation::AnimatableProperty::X => {
                                        let (_, y) = tw.get_position();
                                        tw.set_position(*value, y);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::Y => {
                                        let (x, _) = tw.get_position();
                                        tw.set_position(x, *value);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::Width => {
                                        let (_, h) = tw.get_size();
                                        tw.set_size(*value, h);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::Height => {
                                        let (w, _) = tw.get_size();
                                        tw.set_size(w, *value);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::Opacity => {
                                        // TODO: Widget trait 暂不支持 opacity
                                    }
                                    // M10：PathAnimation 位置/朝向应用
                                    crate::component::widget::property_animation::AnimatableProperty::PathPositionX => {
                                        let (_, y) = tw.get_position();
                                        tw.set_position(*value, y);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::PathPositionY => {
                                        let (x, _) = tw.get_position();
                                        tw.set_position(x, *value);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::PathRotation => {
                                        tw.set_rotation(*value);
                                    }
                                    // M8·E1：非 3d 构建下，Scene3D 不存在，实体变换属性无目标，自然 no-op
                                    _ => {}
                                }
                                self.dirty_widgets.insert(target_id);
                            }
                        }
                    }
                }
            }
            // 触发 @finished 回调
            if let Some(_handler) = on_finished {
                let event = crate::event::event::Event::new(
                    crate::event::event::EventType::Triggered,
                    *anim_id,
                ).with_value(*value as f64);
                events.push(event);
            }
        }

        // BehaviorAnimation 任意数值属性目标（Custom）应用：按 binding 名命中目标控件，
        // 经 Widget::set_attr 按属性名写回（组件的 BindableWidget 生成实现负责解析回填字段），
        // 命中即标脏触发局部重绘。几何/透明度目标已在上面 prop_changes 通路处理，此处不重复。
        for (target_name, attr_name, value) in &ba_custom_changes {
            if let Some(target_id) = self.get_widget_id_by_binding(target_name) {
                if let Some(target_widget) = self.widgets.get(&target_id) {
                    if let Ok(mut tw) = target_widget.lock() {
                        tw.set_attr(attr_name, &format!("{}", value));
                        self.dirty_widgets.insert(target_id);
                    }
                }
            }
        }

        // 注：光标闪烁由 app 的 LoadingTick 分支单独驱动（registry.tick_cursor_blink），
        // 此处不再调用，避免动画存在时被重复驱动导致闪烁频率翻倍。

        // 驱动 ScrollView 内部（非顶层）动画组件：这些子组件不在 anim_widget_ids 中，
        // 上面的循环触达不到，需单独取出 ScrollView 推进其内部 Loading/Progress。
        // 同一次扫描顺带收集顶层 List（其滚动渐进/惯性动画需逐帧推进，与 SV 同一惯例）。
        let mut scroll_entries: Vec<(u64, WidgetPtr)> = Vec::new();
        let mut list_entries: Vec<(u64, WidgetPtr)> = Vec::new();
        // 顶层 Tree/Table/TextArea/RichEditor：滚动渐进/惯性动画同样需逐帧推进（与 SV/List 同一惯例）
        let mut scroll_adv_entries: Vec<(u64, WidgetPtr)> = Vec::new();
        // M21·E6：顶层 Splitter 面板子件（Path A 展平、不进主注册表）的动画需宿主下钻驱动，
        // 与 ScrollView 内部动画同一惯例（设计器编辑区 FrameAnimation 即挂在此处）。
        let mut splitter_entries: Vec<(u64, WidgetPtr)> = Vec::new();
        for (id, w) in self.widgets.iter() {
            if let Ok(gw) = w.lock() {
                if gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    .is_some()
                {
                    scroll_entries.push((*id, w.clone()));
                } else if gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::splitter::Splitter>()
                    .is_some()
                {
                    splitter_entries.push((*id, w.clone()));
                } else if gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::list::List>()
                    .is_some()
                {
                    list_entries.push((*id, w.clone()));
                } else if gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::tree::Tree>()
                    .is_some()
                    || gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::table::Table>()
                    .is_some()
                    || gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::textarea::TextArea>()
                    .is_some()
                    || gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                    .is_some()
                {
                    scroll_adv_entries.push((*id, w.clone()));
                }
            }
        }
        for (sid, sptr) in scroll_entries {
            let (advanced, inner_events) = if let Ok(mut w) = sptr.lock() {
                match w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    Some(scroll) => {
                        // 先推进自身滚动渐进/惯性动画（改 scroll_offset），再驱动内部动画子组件。
                        let mut adv = scroll.advance_scroll_anim();
                        if scroll.tick_animations() {
                            adv = true;
                        }
                        // 冒泡内部 FrameAnimation 的 @triggered 事件与滚动动画冒泡的 @scroll
                        (adv, scroll.take_pending_events())
                    }
                    None => (false, Vec::new()),
                }
            } else {
                (false, Vec::new())
            };
            if !inner_events.is_empty() {
                events.extend(inner_events);
            }
            if advanced {
                has_anim = true;
                self.dirty_widgets.insert(sid);
                // 滚动动画推进后，内嵌 Html/Video 叠加层需跟随平移（与滚轮/拖拽路径一致）
                if let Ok(w) = sptr.lock() {
                    if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                        Self::update_html_overlay_for_scroll(scroll);
                        Self::update_video_overlay_for_scroll(scroll);
                    }
                }
            }
        }

        for (lid, lptr) in list_entries {
            let advanced = if let Ok(mut w) = lptr.lock() {
                match w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    Some(list) => list.advance_scroll_anim(),
                    None => false,
                }
            } else {
                false
            };
            if advanced {
                has_anim = true;
                self.dirty_widgets.insert(lid);
            }
        }

        // M21·E6：驱动顶层 Splitter 面板内动画子件并回收其冒泡事件（FrameAnimation
        // @triggered 等）——面板子件不在主注册表，需宿主 tick_animations 下钻推进。
        // tick_animations 把「有在跑动画需继续驱动」(keep_alive) 与「本帧确有像素变化」(needs_repaint)
        // 分开返回：仅 needs_repaint 时才标脏宿主 Splitter 全屏；keep_alive 只置 has_anim 让 LoadingTick
        // 保活轮询。否则编辑器面板内的常驻心跳帧（running 的 FrameAnimation）会每帧空标脏 → 每帧全屏
        // present（≈32ms/帧）钉死 UI 线程（设计器「打开工程后卡死、项目树点不开」即此）。
        for (spid, sptr) in splitter_entries {
            let (needs_repaint, keep_alive, inner_events) = if let Ok(mut w) = sptr.lock() {
                match w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    Some(splitter) => {
                        let (repaint, keep) = splitter.tick_animations();
                        (repaint, keep, splitter.take_pending_events())
                    }
                    None => (false, false, Vec::new()),
                }
            } else {
                (false, false, Vec::new())
            };
            if !inner_events.is_empty() {
                events.extend(inner_events);
            }
            if keep_alive {
                has_anim = true;
            }
            if needs_repaint {
                // 面板子件真实变化且不在脏区体系内，需整帧重绘宿主 Splitter 才能反映其变化
                self.mark_dirty_full(spid);
            }
        }

        for (aid, aptr) in scroll_adv_entries {
            let advanced = if let Ok(mut w) = aptr.lock() {
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    tree.advance_scroll_anim()
                } else if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    table.advance_scroll_anim()
                } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    ta.advance_scroll_anim()
                } else if let Some(re) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    re.advance_scroll_anim()
                } else {
                    false
                }
            } else {
                false
            };
            if advanced {
                has_anim = true;
                self.dirty_widgets.insert(aid);
            }
        }

        // M26：驱动在途状态过渡 / 隐式动画补间——按 `now_ms` 推进进度、缓动插值写回宿主属性。
        // 与 `PropertyAnimation` 共用同一 `EasingCurve` + 时间轴口径，但目标是「宿主某属性写值」而非可视件。
        // 首帧锚定 `start_ms`；`progress>=1` 即完成并从 `active_tweens` 移除。写回走 `set_attr` 直写 + 固化
        // `attr_value_memo` + 标脏，**不走** `set_widget_attr`（避开隐式拦截二次起补）。目标件已消失 ⇒ 丢弃该补间。
        if !self.active_tweens.is_empty() {
            let mut idx = 0usize;
            while idx < self.active_tweens.len() {
                let pending_start = self.active_tweens[idx].start_ms;
                let start = if pending_start == 0 {
                    self.active_tweens[idx].start_ms = now_ms;
                    now_ms
                } else {
                    pending_start
                };
                let dur = self.active_tweens[idx].duration_ms;
                let easing = self.active_tweens[idx].easing;
                let from = self.active_tweens[idx].from;
                let to = self.active_tweens[idx].to;
                let tid = self.active_tweens[idx].target;
                let tattr = self.active_tweens[idx].attr.clone();
                let raw = if dur == 0 {
                    1.0
                } else {
                    (now_ms.saturating_sub(start) as f32) / (dur as f32)
                };
                let raw = raw.clamp(0.0, 1.0);
                let cur = from.lerp(&to, easing.apply(raw));
                let finished = raw >= 1.0;
                let val_str = cur.to_attr_string();
                if self.widgets.contains_key(&tid) {
                    if let Some(wptr) = self.widgets.get(&tid) {
                        if let Ok(mut w) = wptr.lock() {
                            w.set_attr(&tattr, &val_str);
                        }
                        self.attr_value_memo.insert((tid, tattr), val_str);
                        self.dirty_widgets.insert(tid);
                        has_anim = true;
                    }
                    if finished {
                        self.active_tweens.remove(idx);
                    } else {
                        idx += 1;
                    }
                } else {
                    // 目标件已随子树重建消失：丢弃补间，不前进 idx（remove 后后继元素自然前移）。
                    self.active_tweens.remove(idx);
                }
            }
        }

        (has_anim, events)
    }

    /// Overlay 是否刚发生变化（新增/移除），需要全量渲染
    pub fn overlay_just_changed(&self) -> bool {
        self.overlay_changed
    }

    /// Overlay 是否刚被移除（需要全量渲染来恢复被遮挡的内容）
    pub fn overlay_just_removed(&self) -> bool {
        self.overlay_removed
    }

    /// 渲染所有 Overlay 条目（在所有普通组件渲染完成后调用）
    pub fn render_overlays(&self, render: &mut dyn Render) {
        for entry in &self.overlay_entries {
            (entry.render_fn)(render);
        }
        // M15 拖拽插入指示线 + 幽灵影像：仅在拖拽 Active 时绘制。
        if self.drag.is_active() {
            // 插入线：行级落点插入位绘一条主色细带（纵向列表/表格=高 2 横线，横向标签条=宽 2 竖线）。
            if let Some((lx, ly, lw, lh)) = self.drag_insert_rect {
                if lw > 0.0 && lh > 0.0 {
                    use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
                    use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
                    use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
                    use huiyu_gui_ui::style::color::Color;
                    use huiyu_gui_ui::style::color_style::ColorStyle;
                    let theme = crate::theme::get_theme();
                    let c = Color::rgba(theme.primary_color.red, theme.primary_color.green, theme.primary_color.blue, 235);
                    let rect = Rectangle::new(lx as i32, ly as i32, lw.max(1.0) as i32, lh.max(1.0) as i32);
                    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
                }
            }
            if let Some(ghost) = &self.drag_ghost {
                ghost.render(render);
            }
        }
        // M33·K1 通用焦点环：在所有普通组件与 Overlay 之后统一绘制，故恒压在最上层
        //（含浮层内件），不被后续面板遮挡。
        self.render_focus_ring(render);
    }

    /// 检测 Overlay 层是否被点击
    ///
    /// 从后往前遍历（后注册的在最上层），返回命中的 source_id
    pub fn overlay_hit_test(&self, x: f32, y: f32) -> Option<u64> {
        // 从后往前遍历，后注册的在上层
        for entry in self.overlay_entries.iter().rev() {
            let (bx, by, bw, bh) = entry.bounds;
            if x >= bx && x <= bx + bw && y >= by && y <= by + bh {
                if (entry.click_fn)(x, y) {
                    return Some(entry.source_id);
                }
            }
        }
        None
    }

    /// 获取所有 Overlay 条目的边界区域列表（用于脏渲染时判断重叠）
    pub fn get_overlay_bounds(&self) -> Vec<(f32, f32, f32, f32)> {
        self.overlay_entries.iter().map(|e| e.bounds).collect()
    }

    pub fn has_expanded_select(&self) -> bool {
        for widget_ptr in self.widgets.values() {
            if let Ok(widget) = widget_ptr.lock() {
                if let Some(select) = widget.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if select.is_expanded {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn mark_select_collapsed(&mut self) {
        self.select_just_collapsed = true;
    }

    pub fn was_select_just_collapsed(&self) -> bool {
        self.select_just_collapsed
    }

    /// 标记需要重注册 overlay 的 widget（Select filterable 模式下 filter_text 变化时调用）
    pub fn mark_overlay_reregister(&mut self, widget_id: u64) {
        self.pending_overlay_reregister.insert(widget_id);
    }

    /// 取出并清空需要重注册 overlay 的 widget ID 集合
    pub fn take_overlay_reregister(&mut self) -> HashSet<u64> {
        std::mem::take(&mut self.pending_overlay_reregister)
    }

    /// 设置 Select 的过滤后选项索引（供 View 层通过 filter-method 回调后调用）
    pub fn set_filtered_options(&mut self, widget_id: u64, indices: Vec<usize>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    select.set_filtered_options(indices);
                    self.dirty_widgets.insert(widget_id);
                    // 如果当前展开，需要重注册 overlay
                    if select.is_expanded {
                        self.pending_overlay_reregister.insert(widget_id);
                    }
                    return true;
                }
            }
        }
        false
    }

    /// 处理 pending overlay 重注册（在 render 之前调用）
    pub fn process_overlay_reregister(&mut self) {
        let reregister_ids = std::mem::take(&mut self.pending_overlay_reregister);
        for id in reregister_ids {
            self.unregister_overlay(id);
            // 先收集需要创建 overlay 的信息，避免借用冲突。
            // 源组件可能不在顶层 widgets（片段/ScrollView 内的 Select 只在展开时经
            // `overlay_inner_sources` 登记一份指针），两处都要查，否则搜索框打字后
            // 下拉列表仍是旧的过滤结果。
            let source = self
                .widgets
                .get(&id)
                .cloned()
                .or_else(|| self.overlay_inner_sources.get(&id).cloned());
            let overlay_to_register = {
                if let Some(widget_ptr) = source {
                    if let Ok(w) = widget_ptr.lock() {
                        if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                            if select.is_expanded {
                                Some(select.create_overlay_entry(id))
                            } else {
                                None
                            }
                        } else if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                            // Dialog：内容子组件状态（打字/光标/勾选）变化 → 以新快照重注册 Overlay 全量重画面板
                            if dialog.is_visible {
                                Some(dialog.create_overlay_entry(id, self.window_width, self.window_height))
                            } else {
                                None
                            }
                        } else if let Some(drawer) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>() {
                            // Drawer：同 Dialog，内容子组件状态变化 → 以新快照重注册 Overlay 全量重画面板
                            if drawer.is_visible {
                                Some(drawer.create_overlay_entry(id, self.window_width, self.window_height))
                            } else {
                                None
                            }
                        } else if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                            // FloatLayout：同 Dialog，内容子组件状态变化 → 以新快照重注册 Overlay 全量重画面板
                            if fl.is_visible {
                                Some(fl.create_overlay_entry(id, self.window_width, self.window_height))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(overlay) = overlay_to_register {
                self.register_overlay(overlay);
            } else if !self.widgets.contains_key(&id) {
                // 内部件已收起（或不再需要 Overlay）：清掉源映射，
                // 避免后续点击/悬停按旧 id 命中已失效的指针
                self.overlay_inner_sources.remove(&id);
            }
        }
    }

    pub fn render_dirty_widgets(&self, render: &mut dyn Render) {
        // 渲染脏 widgets（不渲染 overlay，由调用方负责）
        for id in &self.dirty_widgets {
            if let Some(widget_ptr) = self.widgets.get(id) {
                if let Ok(mut widget) = widget_ptr.lock() {
                    // 滚动条"外挂"窗口最右边缘：渲染前把视口宽度告知 ScrollView
                    if let Some(scroll) = widget.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                        scroll.viewport_width = self.window_width;
                    }
                    widget.render(render);
                }
            }
        }
    }

    /// 只渲染脏 widgets，不渲染 overlay 层
    pub fn render_dirty_widgets_only(&self, render: &mut dyn Render) {
        for id in &self.dirty_widgets {
            if let Some(widget_ptr) = self.widgets.get(id) {
                if let Ok(mut widget) = widget_ptr.lock() {
                    if let Some(scroll) = widget.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                        scroll.viewport_width = self.window_width;
                    }
                    widget.render(render);
                }
            }
        }
    }

    // ===== 整页末尾统一合成主树徽标标记（框架根治徽标溢出被常驻层/rail 覆盖）=====

    /// 清空主树徽标收集表：由 `WidgetFactory::render_tree_for_view_sync` 在每次整树渲染入口调用，
    /// 随后主递归 [`push_badge_mark`](Self::push_badge_mark) 重新收集本视图主树的 Badge。
    /// 常驻层(rail)经同一入口渲染，清的是 rail 自己的表，二者互不串扰。
    pub fn reset_badge_marks(&self) {
        self.badge_mark_widget_ids.borrow_mut().clear();
    }

    /// 登记一个主树徽标 id（主递归命中 Badge 时调用；整树渲染入口已先 [`reset_badge_marks`](Self::reset_badge_marks)）。
    pub fn push_badge_mark(&self, id: u64) {
        self.badge_mark_widget_ids.borrow_mut().push(id);
    }

    /// 整页末尾统一合成徽标标记：重放主树徽标的**标记**（数字/圆点），令其压在内容与常驻层(rail)之上。
    ///
    /// 只画标记（[`Badge::render_mark`](crate::component::widget::badge::Badge::render_mark)），
    /// 不重画背景与包裹内容。调用点须落在**基础层末尾**——rail 无裁剪整带重绘之后、
    /// flush_shapes/save_background/render_overlays 之前——这样被 rail 盖掉的徽标溢出会重新压回上层，
    /// 且背景快照也含标记。收集表只含主树徽标，故 ScrollView/Splitter/Tab/Dialog 自渲染子树内的
    /// 徽标不受影响（其标记仍按视口裁剪由各自宿主内联绘制）。已销毁徽标经 [`Self::get`] 落空自动跳过。
    pub fn render_badge_marks(&self, render: &mut dyn Render) {
        for id in self.badge_mark_widget_ids.borrow().iter() {
            if let Some(widget_ptr) = self.widgets.get(id) {
                if let Ok(w) = widget_ptr.lock() {
                    if let Some(badge) = w.as_any().downcast_ref::<crate::component::widget::badge::Badge>() {
                        badge.render_mark(render);
                    }
                }
            }
        }
    }

    pub fn has_focused_input(&self) -> bool {
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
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
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        return true;
                    }
                }
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    if tab.has_focused_input() {
                        return true;
                    }
                }
                if let Some(pg) = w.as_any().downcast_ref::<crate::component::widget::pagination::Pagination>() {
                    if pg.is_jumper_focused() {
                        return true;
                    }
                }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.has_focused_input() {
                        return true;
                    }
                }
                // S1：Splitter 聚焦子件（内部持有的 Input/TextArea）
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    if splitter.has_focused_input() {
                        return true;
                    }
                }
                if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                    if dialog.is_visible && dialog.has_focused_input() {
                        return true;
                    }
                }
                if let Some(drawer) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>() {
                    if drawer.is_visible && drawer.has_focused_input() {
                        return true;
                    }
                }
                if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                    if fl.is_visible && fl.has_focused_input() {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 重扫聚焦输入，写入 `Application::ime_mode` 软键盘类型信号（0=无 1=单行 2=多行 3=数字 4=密码）。
    /// 由 core 在处理 MousePressedEvent 后调用（点击是焦点唯一入口），Android backend 主线程
    /// 轮询该信号跃迁以弹/收软键盘。与 has_focused_input 同源遍历；各容器自报 ime_mode
    ///（未聚焦返回 0，不中断扫描；首个非 0 即赢家——全局单一聚焦输入不变式）。
    pub fn update_ime_mode(&self) {
        let mut mode: u8 = 0;
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        mode = if input.is_password { 4 } else if input.is_number { 3 } else { 1 };
                        break;
                    }
                }
                if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused { mode = 2; break; }
                }
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused { mode = 2; break; }
                }
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    let m = tab.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                if let Some(pg) = w.as_any().downcast_ref::<crate::component::widget::pagination::Pagination>() {
                    if pg.is_jumper_focused() { mode = 3; break; }
                }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    let m = scroll.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                // S1：Splitter 聚焦子件的软键盘类型
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    let m = splitter.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                    let m = dialog.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                if let Some(drawer) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>() {
                    let m = drawer.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                    let m = fl.ime_mode();
                    if m != 0 { mode = m; break; }
                }
            }
        }
        let app = huiyu_gui_core::common::global_api::get_instance();
        let prev = app.ime_mode.swap(mode, std::sync::atomic::Ordering::Relaxed);
        // Android 专属唤醒：本函数跑在 huiyu-ui-loop 线程，跃迁处理在 winit 主线程的
        // UserEvent::ImePoll 事件臂。每次点击聚焦输入（mode>0）都要投递，而非仅跃迁时：
        // 用户用返回键/下拉手势收起键盘面板时焦点未丢、信号不跃迁，再点输入框若无本次
        // 投递则无人重弹（真机复现：收起后再点时而不出）。mode==0 不发（无焦点无需弹）。
        #[cfg(target_os = "android")]
        if prev != mode || mode > 0 {
            if prev != mode {
                // 取证面包屑：弹/收每一次跃迁都留痕，与壳 HuiyuIme.show/hide 日志对账断链位置。
                tracing::debug!("ime_mode 跃迁 {prev} -> {mode}");
            }
            if let Some(proxy) = app.event_loop_proxy.as_ref() {
                let _ = proxy.send_event(huiyu_gui_core::app::app::UserEvent::ImePoll);
            }
        }
        #[cfg(not(target_os = "android"))]
        let _ = prev;
    }

    /// 帧同步驱动光标闪烁（由 tick_loading_widgets 调用）
    /// 返回 true 表示有光标可见性变化需要重绘
    pub fn tick_cursor_blink(&mut self) -> bool {
        let mut changed = false;
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if tab.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    // S1：Splitter 子件由自身 render 绘制，光标闪烁标脏重绘即可
                    if splitter.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    if dialog.is_visible && dialog.tick_cursor() {
                        changed = true;
                        // 光标闪烁态存于共享子组件，仅需重绘 Overlay 层（不重注册，避免条目抖动）
                        self.overlay_dirty = true;
                    }
                } else if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    if drawer.is_visible && drawer.tick_cursor() {
                        changed = true;
                        // 同 Dialog：光标闪烁仅需重绘 Overlay 层（不重注册，避免条目抖动）
                        self.overlay_dirty = true;
                    }
                } else if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    if fl.is_visible && fl.tick_cursor() {
                        changed = true;
                        // 同 Dialog：光标闪烁仅需重绘 Overlay 层（不重注册，避免条目抖动）
                        self.overlay_dirty = true;
                    }
                }
            }
        }
        changed
    }

    /// 清除所有基础层组件的焦点和 hover 状态
    /// 在 overlay/Select 等拦截点击时调用，确保 Input/TextArea/Select 等组件正确失焦
    /// `exclude_id` 指定不需要清除焦点的组件 ID（通常是被点击的 Select）
    fn clear_base_layer_focus_and_hover(&mut self, events: &mut Vec<Event>, exclude_id: Option<u64>) {
        for (id, widget) in self.widgets.iter() {
            if exclude_id == Some(*id) {
                continue;
            }
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        // InputNumber：失焦先把输入解析/钳制/按精度归一化，再据规范化后的文本判断是否变化
                        if input.is_number {
                            input.normalize_number();
                        }
                        // 失焦提交：内容相对聚焦时发生变化则额外派发 @change（Element 语义）
                        let changed = input.text != input.text_on_focus;
                        let cur = input.text.clone();
                        input.set_focused(false);
                        events.push(Event::new(EventType::Blur, *id));
                        if changed {
                            events.push(Event::new(EventType::Change, *id).with_value(cur));
                        }
                    }
                    if input.is_hovered {
                        input.is_hovered = false;
                    }
                    // 始终将 Input 加入 dirty_widgets，确保重新渲染
                    // 即使 is_focused/is_hovered 已经是 false，屏幕上可能仍显示旧的蓝色边框
                    self.dirty_widgets.insert(*id);
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        // 失焦提交：内容相对聚焦时发生变化则额外派发 @change（Element 语义）
                        let changed = textarea.text != textarea.text_on_focus;
                        let cur = textarea.text.clone();
                        textarea.set_focused(false);
                        events.push(Event::new(EventType::Blur, *id));
                        if changed {
                            events.push(Event::new(EventType::Change, *id).with_value(cur));
                        }
                    }
                    if textarea.is_hovered {
                        textarea.is_hovered = false;
                    }
                    // 始终将 TextArea 加入 dirty_widgets
                    self.dirty_widgets.insert(*id);
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        let changed = rich.text != rich.text_on_focus;
                        let cur = rich.plain_text();
                        rich.close_menu();
                        rich.table_focus = None;
                        rich.set_focused(false);
                        events.push(Event::new(EventType::Blur, *id));
                        if changed {
                            events.push(Event::new(EventType::Change, *id).with_value(cur));
                        }
                    }
                    if rich.is_hovered {
                        rich.is_hovered = false;
                    }
                    rich.toolbar_hot = None;
                    self.dirty_widgets.insert(*id);
                }
                // Code：可编辑时失焦清除光标/焦点态（编辑回写走 @input，失焦不再补发 @change）
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    if code.is_focused {
                        code.set_focused(false);
                        events.push(Event::new(EventType::Blur, *id));
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    if select.is_focused {
                        select.is_focused = false;
                    }
                    if select.is_hovered {
                        select.is_hovered = false;
                    }
                    // 始终将 Select 加入 dirty_widgets
                    self.dirty_widgets.insert(*id);
                }
                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if button.is_hovered {
                        button.is_hovered = false;
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    if slider.is_hovered {
                        use crate::operation::hoverable::Hoverable;
                        slider.handle_mouse_move(-1.0, -1.0);
                        self.dirty_widgets.insert(*id);
                    }
                }
                // Pagination：跳转框聚焦/悬停高亮随失焦清除（卡片不自持背景，需全量重绘擦除光标）
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    if pg.clear_interaction() {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    use crate::operation::hoverable::Hoverable;
                    if tab.is_hovered() {
                        tab.handle_mouse_move(-1.0, -1.0);
                        self.dirty_widgets.insert(*id);
                    }
                    // 清除 Tab 内部 Input/TextArea 的焦点
                    if tab.clear_input_focus() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.clear_input_focus() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                // Splitter：面板内 Input/TextArea 的焦点由其自持，点别处同样需失焦
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.clear_input_focus() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                // Badge: 清除内部子组件（Button/Label）的 hover 状态
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                    if badge.clear_content_interaction() {
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
        // M33·K1 中心焦点指针归位：清焦点后，被排除件(exclude_id)若存在则仍持焦，否则无焦点。
        // 与各件自身 is_focused 取并集，令 Tab 遍历起点/焦点环/浮层归还统一以此为准。
        self.focused_id = exclude_id;
    }

    /// M18·F1 覆盖层拦截的失焦副作用：按下命中**拦截型常驻覆盖层**时内容层收不到按下
    /// （命中优先独占派发，不走双发），但内容中聚焦的输入/展开态仍需照常清除——对齐
    /// 「不相交双发」模式下内容层收到按下时的 blur 行为。上抛 Blur/Change 事件（与
    /// [`handle_mouse_click`](Self::handle_mouse_click) 同形），由调用方走既有校验/回调链。
    pub fn blur_focus_for_overlay_press(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        self.clear_base_layer_focus_and_hover(&mut events, None);
        events
    }

    /// 右键（上下文菜单）派发：命中 bounds 包含点击点的所有 widget，派发 `ContextMenu` 事件
    /// （value="x,y" 窗口坐标；`@contextmenu` handler 名经 EventType::from_str 通用注册）。
    /// 不进左键交互链：不清焦点/hover、不收起已展开面板，保持当前 UI 状态。
    /// 右键落在非 Tooltip Overlay（下拉/弹框面板）bounds 内时吞掉，不穿透到底层组件。
    /// M34·H2 右键派发门面：命中浮层内容子件时改为在其作用域内跑通用链（单趟互斥）。
    /// 抽屉里写 `@contextmenu` 的 Table/Tree/Label 由此获得与基础层完全同款的命中派发。
    pub fn handle_context_menu(&mut self, x: f32, y: f32) -> Vec<Event> {
        if let Some(h) = self.scope_host_at(x, y, true) {
            if self.begin_host_scope(h) {
                let events = self.handle_context_menu_inner(x, y);
                self.end_host_scope();
                return events;
            }
        }
        self.handle_context_menu_inner(x, y)
    }

    fn handle_context_menu_inner(&mut self, x: f32, y: f32) -> Vec<Event> {
        let in_overlay = self.overlay_entries.iter().any(|entry| {
            // Tooltip 气泡不拦截（与左键点击穿透语义一致）
            if self.is_tooltip_overlay(entry.source_id) {
                return false;
            }
            // M34·H2 作用域内宿主自身条目透明（否则抽屉面板的全窗 bounds 会吞掉子件的右键）
            if self.is_scope_host(entry.source_id) {
                return false;
            }
            let (bx, by, bw, bh) = entry.bounds;
            x >= bx && x <= bx + bw && y >= by && y <= by + bh
        });
        if in_overlay {
            return Vec::new();
        }

        let mut events = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                    events.push(Event::new(EventType::ContextMenu, *id)
                        .with_value(format!("{:.0},{:.0}", x, y)));
                }
                // ScrollView/TabControl 内部内容组件穿透命中（含 Label 等非交互组件，
                // template_id 即 @contextmenu 注册的组件 id）
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for tid in scroll.collect_context_menu_targets(x, y) {
                        events.push(Event::new(EventType::ContextMenu, tid)
                            .with_value(format!("{:.0},{:.0}", x, y)));
                    }
                }
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    for tid in tab.collect_context_menu_targets(x, y) {
                        events.push(Event::new(EventType::ContextMenu, tid)
                            .with_value(format!("{:.0},{:.0}", x, y)));
                    }
                }
            }
        }
        events
    }

    /// M34·H2 按下派发门面：命中浮层宿主的**内容子件**时，改为把该宿主的内容子件临时主表化，
    /// 再跑那条件了 35+ 组件的通用链（单趟互斥——抽屉里的子件被点，就不该再让基础层抢这一下）。
    ///
    /// 不命中的情况（面板留白 / 标题栏 / ✕ / 遮罩）逐字沿用旧链：宿主自身的 chrome 关闭语义零回归。
    /// 基础层的失焦副作用在本门面里、**换表前**清（与旧链入口处那次 `clear_base_layer_focus_and_hover`
    /// 等价；一旦换表，该次清理只能够到子件、基础层就漏 @blur/@change 了）。
    pub fn handle_mouse_click(&mut self, x: f32, y: f32, render: &mut dyn Render) -> Vec<Event> {
        // M34·H3 孤儿浮层自愈：上一轮在抽屉/对话框里展开的下拉，若宿主已由 `visible: {{...}}` 绑定
        // 直接置不可见（不经 show/hide 入口、也不注销 Overlay），此刻会永久挂在 Overlay 层吃掉点击。
        self.gc_orphan_host_overlays();
        let mut events = Vec::new();
        let host = self.scope_host_at(x, y, true);
        let scoped = match host {
            Some(h) => {
                self.clear_base_layer_focus_and_hover(&mut events, None);
                self.begin_host_scope(h)
            }
            None => false,
        };
        // 登记本次按下的宿主：抬起/拖拽必须回到同一作用域（不能靠抬起坐标重新判定）
        self.last_press_host = if scoped { host } else { None };
        events.extend(self.handle_mouse_click_inner(x, y, render));
        if scoped {
            self.end_host_scope();
        }
        events
    }

    fn handle_mouse_click_inner(&mut self, x: f32, y: f32, render: &mut dyn Render) -> Vec<Event> {
        let mut events = Vec::new();

        // M33·K2 模态协调（入口、**先于**下方 `clear_base_layer_focus_and_hover` 清焦点）：
        // 上一事件回调刚开的浮层此时已置可见，需先捕获 opener（= 开前焦点）再被清焦点覆盖。
        self.sync_modal_frames();

        /// Overlay 操作（延迟执行，避免借用冲突）
        enum OverlayAction {
            Register(OverlayEntry),
            Unregister(u64),
        }

        // 点击时先清除所有组件的焦点和 hover 状态
        // 后续的点击处理会为被点击的组件重新设置焦点
        self.clear_base_layer_focus_and_hover(&mut events, None);

        // 每次按下先复位所有 List 的待提交点击（独立 + ScrollView 内嵌套），随后本轮命中的
        // List 会在各自按下处理里重新记录 pending。抬起后的 MouseClickEvent 只在本轮 pending
        // 上提交——保证上一次手势（拖动滚动未产生点击）残留的 pending 不会被后续无关轻点误提交。
        self.reset_all_list_pending();

        // 1. 最高优先级：全局通知处理
        // 检查点击是否在通知区域内
        if let Some(notification_id) = self.notification_close_hit_test(x, y) {
            self.remove_notification(notification_id);
            return events;
        }
        // 检查点击是否在通知区域内（非关闭按钮），阻止传播到基础层
        if self.notification_hit_test(x, y) {
            return events;
        }

        // 1. 优先检测 Overlay 层是否被点击（弹框/下拉等覆盖层优先接收事件）
        let overlay_hit = self.overlay_hit_test(x, y);
        // M34·H2 作用域内：宿主自身的 Overlay 条目对命中判定透明，否则本处恒返回宿主 id →
        // 走 Overlay 分支 → 在下方 `return events` 早退，子件的通用链永远进不去。
        let overlay_hit = match overlay_hit {
            Some(sid) if self.is_scope_host(sid) => None,
            other => other,
        };

        // 检查点击是否在 overlay bounds 内（即使 click_fn 未命中，也不应传播到基础层）
        let click_in_overlay_bounds = self.overlay_entries.iter().any(|entry| {
            // Tooltip 气泡对点击穿透：bounds 内不拦截（否则悬停后点击气泡覆盖的
            // 下方组件会被吞掉）
            if self.is_tooltip_overlay(entry.source_id) {
                return false;
            }
            // 装饰型 Overlay 同 Tooltip 一样对点击穿透（它没有可交互区域，见模块级
            // `is_decorative_overlay_bounds`；正常情况下其零面积 bounds 也命中不了本判定）
            if is_decorative_overlay_bounds(entry.bounds) {
                return false;
            }
            // M34·H2 作用域内宿主自身条目对 bounds 拦截也透明：Drawer 的 bounds 恒为全窗，
            // 不跳过则 `click_in_overlay_bounds` 必真 → 在下方硬门处无条件早退。
            if self.is_scope_host(entry.source_id) {
                return false;
            }
            let (bx, by, bw, bh) = entry.bounds;
            x >= bx && x <= bx + bw && y >= by && y <= by + bh
        });

        // 无论是否命中 overlay，都检查是否有需要关闭的 Popup 文本面板（close_on_click_outside）
        let mut popups_to_close: Vec<u64> = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(popup) = w.as_any().downcast_ref::<crate::component::widget::popup::Popup>() {
                    if popup.is_visible && popup.close_on_click_outside {
                        let inside = x >= popup.x && x <= popup.x + popup.width
                            && y >= popup.y && y <= popup.y + popup.height;
                        if !inside {
                            popups_to_close.push(*id);
                        }
                    }
                }
            }
        }
        for id in &popups_to_close {
            if let Some(widget) = self.widgets.get(id) {
                if let Ok(mut w) = widget.lock() {
                    if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                        popup.hide();
                    }
                }
            }
            self.unregister_overlay(*id);
            self.dirty_widgets.insert(*id);
            // Popup 因点击外部而关闭 → 派发 @close
            events.push(Event::new(EventType::Close, *id));
        }
        if !popups_to_close.is_empty() {
            self.overlay_changed = true;
        }

        // 上下文菜单（ContextMenu）：点击落在所有已展开面板之外 → 关闭整条菜单链并派发 @close。
        // 命中判定用 menu_contains_point 覆盖级联展开的全部子面板并集。
        let mut menus_to_close: Vec<u64> = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(menu) = w.as_any().downcast_ref::<crate::component::widget::context_menu::ContextMenu>() {
                    if menu.is_visible && menu.close_on_click_outside
                        && !menu.menu_contains_point(x, y, self.window_width, self.window_height) {
                        menus_to_close.push(*id);
                    }
                }
            }
        }
        for id in &menus_to_close {
            if let Some(widget) = self.widgets.get(id) {
                if let Ok(mut w) = widget.lock() {
                    if let Some(menu) = w.as_any_mut().downcast_mut::<crate::component::widget::context_menu::ContextMenu>() {
                        menu.hide();
                    }
                }
            }
            self.unregister_overlay(*id);
            self.dirty_widgets.insert(*id);
            events.push(Event::new(EventType::Close, *id));
        }
        if !menus_to_close.is_empty() {
            self.overlay_changed = true;
            self.needs_full_render = true;
        }

        if let Some(hit_source_id) = overlay_hit {
            let mut overlay_action: Option<OverlayAction> = None;
            // Overlay 层被点击，交给对应的源组件处理
            if let Some(widget) = self.resolve_overlay_source(hit_source_id) {
                if let Ok(mut w) = widget.lock() {
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        let was_expanded = select.is_expanded;
                        let old_index = select.selected_index;
                        // 屏幕坐标换算为内容坐标（内部 Select 需加回滚动偏移）
                        let so = select.scroll_offset;
                        use crate::operation::clickable::Clickable;
                        select.handle_mouse_click(x, y + so);
                        // 内部件的 id 不在 `widgets` 里，直接塞 dirty_widgets 画不出来（多选切选项
                        // 后主体标签会不刷新），交由辅助方法反查宿主容器代标脏
                        self.mark_select_host_dirty(hit_source_id, &widget);

                        if was_expanded && !select.is_expanded {
                            // Select 收起，注销 Overlay
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            self.select_just_collapsed = true;
                            // 片段/ScrollView 内的 Select 不在顶层 widgets：注销源映射，并请求整帧重绘
                            // ——收起的增量帧只重画顶层脏件，够不到内部件主体，
                            // 否则主体会停在搜索框/旧选中项上（与 DatePicker 收起路径同口径）
                            if !self.widgets.contains_key(&hit_source_id) {
                                self.overlay_inner_sources.remove(&hit_source_id);
                                self.needs_full_render = true;
                            }
                            if select.selected_index != old_index {
                                events.push(Event::new(EventType::Change, hit_source_id).with_value(select.get_selected_value().unwrap_or("")));
                            }
                        }
                        // 多选：选项切换后下拉保持展开，派发 @change 并以新快照重注册 Overlay 刷新高亮
                        if let Some(cv) = select.take_pending_change() {
                            events.push(Event::new(EventType::Change, hit_source_id).with_value(cv));
                            if select.is_expanded {
                                overlay_action = Some(OverlayAction::Register(select.create_overlay_entry(hit_source_id)));
                            }
                        }
                        // Select 仍在展开状态时无需重新注册 overlay
                        // hovered_index 通过 Arc<AtomicI32> 共享，渲染时动态读取
                    }
                    // DatePicker：日历面板展开时，面板/输入框上的点击都经 Overlay 命中回到这里。
                    // 屏幕坐标换算为内容坐标（内部 DatePicker 需加回滚动偏移）
                    if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                        let so = datepicker.scroll_offset;
                        let action = datepicker.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::date_picker::DatePickerClickAction::Open(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::date_picker::DatePickerClickAction::Close(_) => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // 注销内部源组件映射（与 Select 收起路径一致）
                                self.overlay_inner_sources.remove(&hit_source_id);
                                // 内部 DatePicker 不在顶层 widgets 中，overlay 移除后的增量渲染
                                // (render_dirty_widgets_only) 无法重绘其输入框，需全量重绘以刷新选中日期文本
                                self.needs_full_render = true;
                                if let Some(date_str) = datepicker.get_selected_date() {
                                    events.push(Event::new(EventType::Change, hit_source_id).with_value(date_str));
                                }
                            }
                            crate::component::widget::date_picker::DatePickerClickAction::KeepExpanded(entry) => {
                                // 切换浏览月份：以新快照重注册 Overlay，使面板刷新到新月
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::date_picker::DatePickerClickAction::Clear => {
                                // 点 × 清除：面板本就是收起态（展开时不给清除入口），无需动 Overlay；
                                // 但内部 DatePicker 不在顶层 widgets，增量渲染刷不掉输入框里的旧日期，
                                // 需全量重绘；@change 必须无条件派发空值（不能沿用 Close 的有值才发）。
                                self.needs_full_render = true;
                                events.push(Event::new(EventType::Change, hit_source_id).with_value(""));
                            }
                            crate::component::widget::date_picker::DatePickerClickAction::Ignored => {}
                        }
                    }
                    // ColorPicker：调色面板展开时，面板/色块上的点击都经 Overlay 命中回到这里。
                    // 屏幕坐标换算为内容坐标（内部 ColorPicker 需加回滚动偏移）
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        let so = cp.scroll_offset;
                        let action = cp.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::color_picker::CpClickAction::Open(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::color_picker::CpClickAction::Close(hex) => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                                self.overlay_inner_sources.remove(&hit_source_id);
                                // 内部 ColorPicker 不在顶层 widgets 中，overlay 移除后的增量渲染
                                // 无法重绘其色块，需全量重绘以擦除残留面板
                                self.needs_full_render = true;
                                if let Some(hex) = hex {
                                    events.push(Event::new(EventType::Change, hit_source_id).with_value(hex));
                                }
                            }
                            crate::component::widget::color_picker::CpClickAction::Keep(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                } else {
                                    // 拖拽取色/格式切换：共享视觉态已变化，仅需重绘 Overlay 层
                                    self.overlay_dirty = true;
                                }
                            }
                            crate::component::widget::color_picker::CpClickAction::Ignored => {}
                        }
                    }
                    // Cascader：级联面板展开时，面板/输入框上的点击都经 Overlay 命中回到这里。
                    // 屏幕坐标换算为内容坐标（内部 Cascader 需加回滚动偏移）
                    if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                        let so = ca.scroll_offset;
                        let action = ca.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::cascader::CascaderClickAction::Open(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::cascader::CascaderClickAction::Close(path) => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                                self.overlay_inner_sources.remove(&hit_source_id);
                                // 内部 Cascader 不在顶层 widgets 中，overlay 移除后的增量渲染
                                // 无法重绘其输入框，需全量重绘以擦除残留面板
                                self.needs_full_render = true;
                                if let Some(path) = path {
                                    events.push(Event::new(EventType::Change, hit_source_id).with_value(path));
                                }
                            }
                            crate::component::widget::cascader::CascaderClickAction::Keep => {
                                // 列选中/展开变化：共享视觉态已更新，仅需重绘 Overlay 层
                                self.overlay_dirty = true;
                            }
                            crate::component::widget::cascader::CascaderClickAction::Ignored => {}
                        }
                    }
                    // TreeSelect：下拉树面板展开时，面板/输入框上的点击都经 Overlay 命中回到这里。
                    // 屏幕坐标换算为内容坐标（内部 TreeSelect 需加回滚动偏移）
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        let so = ts.scroll_offset;
                        let action = ts.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::tree_select::TreeSelectClickAction::Open(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::tree_select::TreeSelectClickAction::Close => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                self.overlay_inner_sources.remove(&hit_source_id);
                                self.needs_full_render = true;
                            }
                            crate::component::widget::tree_select::TreeSelectClickAction::Change(csv) => {
                                // 勾选/展开变化：共享视觉态已更新，仅需重绘 Overlay 层；
                                // Some(csv)=勾选变化即时派发 @change，None=仅视觉变化
                                if let Some(cv) = csv {
                                    events.push(Event::new(EventType::Change, hit_source_id).with_value(cv));
                                }
                                self.overlay_dirty = true;
                            }
                            crate::component::widget::tree_select::TreeSelectClickAction::Ignored => {}
                        }
                    }
                    // Pagination：每页条数下拉展开时，面板内的点击都经 Overlay 命中回到这里
                    // （选中某条数→切换 page_size + 收起并派发 @sizechange）。面板几何已在屏幕坐标，
                    // 直接用命中点 x,y（内部件滚动偏移已烘进 create_overlay_entry 的定锚，无需再加 so）。
                    if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                        let before = pg.snapshot();
                        pg.handle_overlay_click(x, y);
                        self.dirty_widgets.insert(hit_source_id);
                        overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                        // 内部件不在顶层 widgets：注销源映射并全量重绘以刷新分页条
                        if !self.widgets.contains_key(&hit_source_id) {
                            self.overlay_inner_sources.remove(&hit_source_id);
                        }
                        self.needs_full_render = true;
                        let after = pg.snapshot();
                        if after.page_size != before.page_size {
                            events.push(Event::new(EventType::SizeChange, hit_source_id).with_value(after.page_size as f64));
                        }
                        if after.current != before.current {
                            events.push(Event::new(EventType::Change, hit_source_id).with_value(after.current as f64));
                        }
                    }
                    // MenuBar：下拉展开时，面板/菜单栏上的点击都经 Overlay 命中回到这里
                    // （选中子项、切换到另一顶级菜单、再次点击同项收起）。
                    // 屏幕坐标换算为内容坐标（内部 MenuBar 需加回滚动偏移）
                    if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                        let so = menu_bar.scroll_offset;
                        let action = menu_bar.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::menu_bar::MenuBarClickAction::Expand(entry) => {
                                overlay_action = Some(OverlayAction::Register(entry));
                            }
                            crate::component::widget::menu_bar::MenuBarClickAction::Collapse(handler) => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                                self.overlay_inner_sources.remove(&hit_source_id);
                                // 内部 MenuBar 不在顶层 widgets 中，overlay 移除后的增量渲染
                                // 无法重绘其菜单栏，需全量重绘以擦除残留下拉面板
                                self.needs_full_render = true;
                                if let Some(h) = handler {
                                    events.push(Event::new(EventType::Click, hit_source_id).with_value(h));
                                }
                            }
                            crate::component::widget::menu_bar::MenuBarClickAction::Ignored => {}
                        }
                    }
                    // SpeedDial：FAB 本体即浮层，常驻 Overlay。触发器/子项/面板外的点击都经 Overlay
                    // 命中回到这里。收起态仍须保留仅触发器的 Overlay（绝不 Unregister 本体），故
                    // Expand/Collapse 均重注册一份反映新状态的常驻 Overlay。
                    // 屏幕坐标换算为内容坐标（内部需加回滚动偏移）
                    if let Some(speed_dial) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                        let so = speed_dial.scroll_offset;
                        let action = speed_dial.handle_press(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            // 按下落在触发器：进入「点击/拖动」待判定态，暂不改 Overlay，
                            // 由 handle_mouse_drag（越过阈值移动）或 handle_mouse_release（纯点击开合）再决定。
                            crate::component::widget::speed_dial::SpeedDialPressAction::StartDrag => {}
                            crate::component::widget::speed_dial::SpeedDialPressAction::Expand(entry) => {
                                // 展开（或点禁用项刷新悬停）：重注册反映展开态的常驻 Overlay
                                overlay_action = Some(OverlayAction::Register(entry));
                            }
                            crate::component::widget::speed_dial::SpeedDialPressAction::CollapseWith(handler) => {
                                // 收起：is_open 已为 false，重注册退化为仅触发器态（不注销本体）
                                overlay_action = Some(OverlayAction::Register(
                                    speed_dial.create_overlay_entry(hit_source_id),
                                ));
                                self.needs_full_render = true;
                                if let Some(h) = handler {
                                    events.push(Event::new(EventType::Click, hit_source_id).with_value(h));
                                }
                            }
                            crate::component::widget::speed_dial::SpeedDialPressAction::Ignored => {}
                        }
                    }
                    // Dialog handling
                    if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                        if dialog.is_visible {
                            let result = dialog.handle_mouse_click(x, y, render);
                            // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                            events.extend(dialog.take_pending_events());
                            if let Some(_) = result {
                                // Dialog closed
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // Create event for the dialog result
                                let result_str = match dialog.result {
                                    crate::component::widget::dialog::DialogResult::Confirm => "confirm",
                                    crate::component::widget::dialog::DialogResult::Cancel => "cancel",
                                    crate::component::widget::dialog::DialogResult::Close => "close",
                                    _ => "close",
                                };
                                events.push(Event::new(EventType::Click, hit_source_id).with_value(result_str.to_string()));
                                // 额外派发语义化事件 @confirm / @cancel / @close
                                let close_evt = match dialog.result {
                                    crate::component::widget::dialog::DialogResult::Confirm => EventType::Confirm,
                                    crate::component::widget::dialog::DialogResult::Cancel => EventType::Cancel,
                                    _ => EventType::Close,
                                };
                                events.push(Event::new(close_evt, hit_source_id));
                            } else if dialog.is_dragging || dialog.is_visible {
                                // Still visible, update overlay (position may have changed due to dragging,
                                // or a content child's visual state changed and needs a full panel redraw)
                                let overlay = dialog.create_overlay_entry(hit_source_id, self.window_width, self.window_height);
                                overlay_action = Some(OverlayAction::Register(overlay));
                            }
                        }
                    }
                    // Drawer handling
                    if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                        if drawer.is_visible {
                            let result = drawer.handle_mouse_click(x, y, render);
                            // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                            events.extend(drawer.take_pending_events());
                            if let Some(_) = result {
                                // Drawer closed：注销 Overlay 并派发 @click(value="close") + 语义化 @close
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                events.push(Event::new(EventType::Click, hit_source_id).with_value("close".to_string()));
                                events.push(Event::new(EventType::Close, hit_source_id));
                            } else if drawer.is_visible {
                                // M34·H2 仍显示：抽屉几何与标题永不变，子件像素由 render_fn 现读现画
                                // → 只需重绘 Overlay 层，不重注册（旧实现每次 chrome 点击都换一份条目）。
                                self.overlay_dirty = true;
                            }
                        }
                    }
                    // FloatLayout handling（非模态悬浮窗：点面板外不关闭，显隐只由 API/绑定驱动）
                    if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                        if fl.is_visible {
                            // 命中面板（含收起球）→ 分发子件事件并置拖拽/缩放/收起态
                            let _hit = fl.handle_mouse_click(x, y, render);
                            // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                            events.extend(fl.take_pending_events());
                            if fl.is_visible {
                                // 仍显示：位置/尺寸/收起态或子件视觉状态可能变化 → 重注册 Overlay 全量重画
                                let overlay = fl.create_overlay_entry(hit_source_id, self.window_width, self.window_height);
                                overlay_action = Some(OverlayAction::Register(overlay));
                            }
                        }
                    }
                    // Popup 文本面板处理
                    if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                        if popup.is_visible {
                            let clicked_inside = popup.handle_mouse_click(x, y);
                            if !popup.is_visible {
                                // Popup closed（handle_mouse_click 内因点击外部而关闭）
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            } else if clicked_inside {
                                // 点击落在 Popup 内部 → 语义「确定」：派发 @confirm，面板保持显示
                                events.push(Event::new(EventType::Confirm, hit_source_id));
                                let overlay = popup.create_overlay_entry(hit_source_id, self.window_width, self.window_height);
                                overlay_action = Some(OverlayAction::Register(overlay));
                            } else {
                                // 点击在外部但不自动关闭（close_on_click_outside=false）：仅刷新 Overlay
                                let overlay = popup.create_overlay_entry(hit_source_id, self.window_width, self.window_height);
                                overlay_action = Some(OverlayAction::Register(overlay));
                            }
                        }
                    }
                    // 上下文菜单（ContextMenu）处理：叶子命中 → 派发 @select（value=标签、item_index=根层序号）并关闭整个菜单；
                    // 分支/分割线/面板留白 → 保持展开（级联子菜单继续可见）；面板外 → 关闭（不派发）。
                    if let Some(menu) = w.as_any_mut().downcast_mut::<crate::component::widget::context_menu::ContextMenu>() {
                        if menu.is_visible {
                            use crate::component::widget::context_menu::MenuClickAction;
                            match menu.menu_click(x, y, self.window_width, self.window_height) {
                                MenuClickAction::Select { label, index } => {
                                    events.push(Event::new(EventType::Select, hit_source_id)
                                        .with_value(label).with_item_index(index as usize));
                                    menu.hide();
                                    overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                    // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                                }
                                MenuClickAction::Branch => {
                                    // 命中分支/分割线/留白：保持菜单展开，无需变更 Overlay
                                }
                                MenuClickAction::Close => {
                                    menu.hide();
                                    overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                    // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                                }
                            }
                        }
                    }
                    // FileDialog：模态文件对话框，点击 Overlay 即关闭（取消）
                    if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::file_dialog::FileDialog>() {
                        if dlg.is_visible {
                            dlg.set_result_cancel();
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                            events.push(Event::new(EventType::Close, hit_source_id));
                        }
                    }
                    // MessageBox：模态消息框，点击 Overlay 即关闭（确认）
                    if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::message_dialog::MessageBox>() {
                        if dlg.is_visible {
                            dlg.set_result(crate::component::widget::message_dialog::MessageBoxResult::Ok);
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                            events.push(Event::new(EventType::Confirm, hit_source_id));
                        }
                    }
                    // ProgressDialog：模态进度框，点击 Overlay 即取消关闭
                    if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::progress_dialog::ProgressDialog>() {
                        if dlg.is_visible {
                            dlg.cancel();
                            dlg.hide();
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                            events.push(Event::new(EventType::Cancel, hit_source_id));
                        }
                    }
                    // AnimalDialog：模态动物选择框，点击 Overlay 即关闭
                    if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::animal_dialog::AnimalDialog>() {
                        if dlg.is_visible {
                            dlg.hide();
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                            events.push(Event::new(EventType::Close, hit_source_id));
                        }
                    }
                }
            }
            // 延迟执行 Overlay 操作
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => {
                    self.unregister_overlay(id);
                    // M34·H2 宿主关闭即连带注销其子件展开的下拉（内层件已随面板失去意义）
                    self.purge_host_child_overlays(id);
                }
                None => {}
            }
            return events;
        }

        // 2. 检查是否有展开的 Select（含内部），点击非 Overlay 区域时收起
        let expanded_select = self.find_expanded_select();

        if let Some((select_id, widget)) = expanded_select {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    let was_expanded = select.is_expanded;
                    let old_index = select.selected_index;
                    // 屏幕坐标换算为内容坐标（内部 Select 需加回滚动偏移）
                    let so = select.scroll_offset;
                    use crate::operation::clickable::Clickable;
                    select.handle_mouse_click(x, y + so);
                    // 内部件的 id 不在 `widgets` 里，直接塞 dirty_widgets 画不出来，
                    // 交由辅助方法反查宿主容器代标脏
                    self.mark_select_host_dirty(select_id, &widget);

                    if was_expanded && !select.is_expanded {
                        overlay_action = Some(OverlayAction::Unregister(select_id));
                        self.select_just_collapsed = true;
                        // 片段/ScrollView 内的 Select 不在顶层 widgets：注销源映射，并请求整帧重绘
                        // ——收起的增量帧只重画顶层脏件，够不到内部件主体，
                        // 否则主体会停在搜索框/旧选中项上（与 DatePicker 收起路径同口径）
                        if !self.widgets.contains_key(&select_id) {
                            self.overlay_inner_sources.remove(&select_id);
                            self.needs_full_render = true;
                        }
                        if select.selected_index != old_index {
                            events.push(Event::new(EventType::Change, select_id).with_value(select.get_selected_value().unwrap_or("")));
                        }
                    }
                    // 多选：选项切换（此路径通常不发生，防御性处理）
                    if let Some(cv) = select.take_pending_change() {
                        events.push(Event::new(EventType::Change, select_id).with_value(cv));
                        if select.is_expanded {
                            overlay_action = Some(OverlayAction::Register(select.create_overlay_entry(select_id)));
                        }
                    }
                }
            }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            // Select 的点击操作已处理完毕，直接返回，不再传播到其他组件
            return events;
        }

        // 2.5 检查是否有展开的 DatePicker（含内部），点击非 Overlay 区域时收起日历面板
        let expanded_dp = self.find_expanded_date_picker();
        if let Some((dp_id, widget)) = expanded_dp {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock() {
                if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                    // 屏幕坐标换算为内容坐标（内部 DatePicker 需加回滚动偏移）
                    let so = datepicker.scroll_offset;
                    let action = datepicker.handle_click(x, y + so, dp_id);
                    self.dirty_widgets.insert(dp_id);
                    match action {
                        crate::component::widget::date_picker::DatePickerClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::Close(_) => {
                            overlay_action = Some(OverlayAction::Unregister(dp_id));
                            // 注销内部源组件映射（与 Select 收起路径一致）
                            self.overlay_inner_sources.remove(&dp_id);
                            // 内部 DatePicker 需全量重绘以刷新输入框（见 Overlay 命中路径同处说明）
                            self.needs_full_render = true;
                            if let Some(date_str) = datepicker.get_selected_date() {
                                events.push(Event::new(EventType::Change, dp_id).with_value(date_str));
                            }
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::KeepExpanded(entry) => {
                            // 切换浏览月份：以新快照重注册 Overlay，使面板刷新到新月
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::Clear => {
                            // 点 × 清除：不动 Overlay（面板本就收起），全量重绘输入框并派发空值 @change
                            self.needs_full_render = true;
                            events.push(Event::new(EventType::Change, dp_id).with_value(""));
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::Ignored => {}
                    }
                }
            }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            return events;
        }

        // 2.55 检查是否有展开的 ColorPicker（含内部），点击非 Overlay 区域时收起调色面板
        let open_cp = self.find_open_color_picker();
        if let Some((cp_id, widget)) = open_cp {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock() {
                if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                    // 屏幕坐标换算为内容坐标（内部 ColorPicker 需加回滚动偏移）
                    let so = cp.scroll_offset;
                    let action = cp.handle_click(x, y + so, cp_id);
                    self.dirty_widgets.insert(cp_id);
                    match action {
                        crate::component::widget::color_picker::CpClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::color_picker::CpClickAction::Close(hex) => {
                            overlay_action = Some(OverlayAction::Unregister(cp_id));
                            // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                            self.overlay_inner_sources.remove(&cp_id);
                            // 内部 ColorPicker 需全量重绘以刷新色块（见 Overlay 命中路径同处说明）
                            self.needs_full_render = true;
                            if let Some(hex) = hex {
                                events.push(Event::new(EventType::Change, cp_id).with_value(hex));
                            }
                        }
                        crate::component::widget::color_picker::CpClickAction::Keep(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            } else {
                                self.overlay_dirty = true;
                            }
                        }
                        crate::component::widget::color_picker::CpClickAction::Ignored => {}
                    }
                }
            }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            return events;
        }

        // 2.56 检查是否有展开的 Cascader（含内部），点击非 Overlay 区域时收起级联面板
        let open_ca = self.find_open_cascader();
        if let Some((ca_id, widget)) = open_ca {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock() {
                if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                    // 屏幕坐标换算为内容坐标（内部 Cascader 需加回滚动偏移）
                    let so = ca.scroll_offset;
                    let action = ca.handle_click(x, y + so, ca_id);
                    self.dirty_widgets.insert(ca_id);
                    match action {
                        crate::component::widget::cascader::CascaderClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::cascader::CascaderClickAction::Close(path) => {
                            overlay_action = Some(OverlayAction::Unregister(ca_id));
                            // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                            self.overlay_inner_sources.remove(&ca_id);
                            // 内部 Cascader 需全量重绘以刷新输入框（见 Overlay 命中路径同处说明）
                            self.needs_full_render = true;
                            if let Some(path) = path {
                                events.push(Event::new(EventType::Change, ca_id).with_value(path));
                            }
                        }
                        crate::component::widget::cascader::CascaderClickAction::Keep => {
                            self.overlay_dirty = true;
                        }
                        crate::component::widget::cascader::CascaderClickAction::Ignored => {}
                    }
                }
            }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            return events;
        }

        // 2.68 检查是否有展开的 TreeSelect（含内部），点击非 Overlay 区域时收起下拉树面板
        let open_ts = self.find_open_tree_select();
        if let Some((ts_id, widget)) = open_ts {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock() {
                if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                    // 屏幕坐标换算为内容坐标（内部 TreeSelect 需加回滚动偏移）
                    let so = ts.scroll_offset;
                    let action = ts.handle_click(x, y + so, ts_id);
                    self.dirty_widgets.insert(ts_id);
                    match action {
                        crate::component::widget::tree_select::TreeSelectClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::tree_select::TreeSelectClickAction::Close => {
                            overlay_action = Some(OverlayAction::Unregister(ts_id));
                            self.overlay_inner_sources.remove(&ts_id);
                            self.needs_full_render = true;
                        }
                        crate::component::widget::tree_select::TreeSelectClickAction::Change(csv) => {
                            if let Some(cv) = csv {
                                events.push(Event::new(EventType::Change, ts_id).with_value(cv));
                            }
                            self.overlay_dirty = true;
                        }
                        crate::component::widget::tree_select::TreeSelectClickAction::Ignored => {}
                    }
                }
            }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            return events;
        }

        // 2.69 检查是否有展开的 Pagination 每页条数下拉（含内部），点击面板外时收起
        let expanded_pg = self.find_expanded_pagination();
        if let Some((pg_id, widget)) = expanded_pg {
            if let Ok(mut w) = widget.lock() {
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    pg.collapse_size_dropdown();
                    self.unregister_overlay(pg_id);
                    if !self.widgets.contains_key(&pg_id) {
                        self.overlay_inner_sources.remove(&pg_id);
                    }
                    self.dirty_widgets.insert(pg_id);
                    self.needs_full_render = true;
                }
            }
            return events;
        }

        // 2.7 检查是否有展开的 MenuBar（含内部），点击非 Overlay 区域时收起下拉面板
        let expanded_mb = self.find_expanded_menu_bar();
        if let Some((mb_id, widget)) = expanded_mb {
            if let Ok(mut w) = widget.lock() {
                if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                    // 点击落在面板/菜单栏之外 → 收起下拉
                    menu_bar.close_menu();
                    self.dirty_widgets.insert(mb_id);
                    self.unregister_overlay(mb_id);
                    self.overlay_inner_sources.remove(&mb_id);
                    self.needs_full_render = true;
                }
            }
            return events;
        }

        // 2.8 检查是否有展开的 SpeedDial（含内部），点击非 Overlay 区域时收起子菜单
        let expanded_sd = self.find_expanded_speed_dial();
        if let Some((sd_id, widget)) = expanded_sd {
            if let Ok(mut w) = widget.lock() {
                if let Some(speed_dial) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    // 点击落在子菜单/触发器之外 → 收起子菜单（非模态，点外收起）。
                    // FAB 本体即常驻浮层，close() 后重注册为仅触发器态，绝不注销本体。
                    speed_dial.close();
                    self.dirty_widgets.insert(sd_id);
                    let entry = speed_dial.create_overlay_entry(sd_id);
                    self.register_overlay(entry);
                    self.needs_full_render = true;
                }
            }
            return events;
        }

        // 点击在 overlay bounds 内但 click_fn 未命中，不传播到基础层
        if click_in_overlay_bounds {
            return events;
        }

        // 2.6 Mask 遮罩层：命中可见遮罩时拦截点击（不传播到其下方组件），
        //     派发 @click；若设置了 close-on-click，则隐藏遮罩并派发 @close。
        {
            let mut hit_mask: Option<u64> = None;
            for (id, widget) in self.widgets.iter() {
                if let Ok(w) = widget.lock() {
                    if let Some(mask) = w.as_any().downcast_ref::<crate::component::widget::mask::Mask>() {
                        if mask.visible
                            && x >= mask.x && x <= mask.x + mask.width
                            && y >= mask.y && y <= mask.y + mask.height {
                            hit_mask = Some(*id);
                            break;
                        }
                    }
                }
            }
            if let Some(mid) = hit_mask {
                if let Some(widget) = self.widgets.get(&mid) {
                    let mut dismissed = false;
                    if let Ok(mut w) = widget.lock() {
                        if let Some(mask) = w.as_any_mut().downcast_mut::<crate::component::widget::mask::Mask>() {
                            if mask.close_on_click {
                                mask.visible = false;
                                dismissed = true;
                            }
                        }
                    }
                    self.dirty_widgets.insert(mid);
                    self.needs_full_render = true;
                    events.push(Event::new(EventType::Click, mid));
                    if dismissed {
                        events.push(Event::new(EventType::Close, mid));
                    }
                    return events;
                }
            }
        }

        // 3. 普通组件点击处理
        let mut overlay_actions: Vec<OverlayAction> = Vec::new();
        // ScrollView 内部 Select 冒泡的 Overlay 请求（循环内只收集，循环后统一应用，
        // 因为循环持有 self.widgets 的不可变借用，不能在其中调用 self.register_overlay）
        let mut scroll_inner_regs: Vec<(u64, Option<WidgetPtr>, OverlayEntry)> = Vec::new();
        let mut scroll_inner_unregs: Vec<u64> = Vec::new();
        // 失焦前置提交：任意按下都先提交仍在编辑中的表格单元格（无论点击落在何处），
        // 并发出 @change。顶层 Table 直接提交；嵌套在 ScrollView/TabControl 内的表格
        // 经容器冒泡提交。原 Table 分支仅在点击落进表格内时提交，导致点击别处不提交——此处补齐。
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_editing() {
                        table.commit_edit();
                        if let Some((row, field, value)) = table.take_last_committed() {
                            events.push(Event::new(EventType::Change, *id)
                                .with_item(row, format!("{}={}", field, value))
                                .with_value(value));
                        }
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                }
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    for (tid, row, field, value) in scroll.commit_inner_table_edits(x, y) {
                        events.push(Event::new(EventType::Change, tid)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    for (tid, row, field, value) in tab.commit_inner_table_edits(x, y) {
                        events.push(Event::new(EventType::Change, tid)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                }
            }
        }
        // 常驻导航互斥选组待处理项：(组名, 被点按钮 id)。基座循环内持有当前 widget 锁，
        // 跨件写 is_active 会死锁，故只记录、循环后统一应用。
        let mut pending_active_radio: Option<(String, u64)> = None;
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                let clicked = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;

                if clicked {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_disabled {
                            // disabled 时不响应点击
                        } else if let Some(dir) = input.step_button_dir(x, y) {
                            // InputNumber：命中步进按钮则增减并冒泡 @input/@change（不抢占文本焦点）
                            let before = input.text.clone();
                            input.apply_step(dir);
                            self.dirty_widgets.insert(*id);
                            if input.text != before {
                                let v = input.text.clone();
                                events.push(Event::new(EventType::Input, *id).with_value(v.clone()));
                                events.push(Event::new(EventType::Change, *id).with_value(v));
                            }
                        } else if input.is_clear_button_clicked(x, y) {
                            input.clear_text();
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Clear, *id));
                        } else if input.is_password_toggle_clicked(x, y) {
                            input.toggle_password_visible();
                            self.dirty_widgets.insert(*id);
                        } else {
                            let was_focused = input.is_focused;
                            input.set_focused(true);
                            // M15·B4 残余：与 TextArea/RichEditor 同法——已声明为可拖拽源且按下落在
                            // 已有非空选区内时让位给 DnD 总线（保留选区供拖动搬运），
                            // 不启动原生「按下拖动扩展选区」，也不动光标。
                            let dnd_take = self.draggable_ids.contains(id) && input.press_starts_text_drag(x, y);
                            if !dnd_take {
                                input.set_cursor_from_click(x, render);
                                input.start_drag_selection(render);
                                input.clear_selection();
                            }
                            self.dirty_widgets.insert(*id);

                            if !was_focused {
                                events.push(Event::new(EventType::Focus, *id));
                            }
                        }
                    } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        let was_focused = textarea.is_focused;
                        textarea.set_focused(true);
                        if textarea.resize_grip_hit(x, y) {
                            textarea.begin_resize(x, y);
                            self.dragging_widget_id = Some(*id);
                        } else if textarea.scrollbar_thumb_hit(x, y, render) {
                            textarea.begin_scrollbar_drag(y, render);
                            self.dragging_widget_id = Some(*id);
                        } else {
                            // M15·B4：本 TextArea 已声明为可拖拽源且按下落在已有非空选区内时，让位给 DnD
                            // 总线（保留选区供拖动搬运），不启动原生「按下拖动扩展选区」，否则两套拖动互相打架。
                            let dnd_take = self.draggable_ids.contains(id) && textarea.press_starts_text_drag(x, y);
                            if !dnd_take {
                                textarea.start_drag_selection(x, y, render);
                                self.dragging_widget_id = Some(*id);
                            }
                        }
                        self.dirty_widgets.insert(*id);
                        if !was_focused {
                            events.push(Event::new(EventType::Focus, *id));
                        }
                    } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        // 颜色选择面板优先：命中色块→应用并关闭；面板内空白→吞掉；面板外→关闭后继续常规处理
                        let mut consumed = false;
                        // 下拉菜单优先：命中项→应用并关闭；菜单内空白→吞掉；工具栏按钮→留给 toggle_menu；其余→关闭后继续常规处理
                        if rich.menu_open() {
                            if let Some(choice) = rich.menu_item_at(x, y) {
                                rich.apply_menu_choice(choice);
                                consumed = true;
                            } else if rich.menu_contains(x, y) {
                                consumed = true;
                            } else if rich.toolbar_hit(x, y).is_none() {
                                rich.close_menu();
                            }
                            self.dirty_widgets.insert(*id);
                        }
                        if !consumed && rich.picker_open() {
                            if let Some(cell) = rich.picker_swatch_at(x, y) {
                                rich.apply_picker_color(cell);
                                consumed = true;
                            } else if rich.picker_contains(x, y) {
                                consumed = true;
                            } else {
                                rich.close_color_picker();
                            }
                            self.dirty_widgets.insert(*id);
                        }
                        if !consumed {
                            // 工具栏命中优先：图片按钮派发 @image（值=pub_name，交 View 打开原生选择器），其余就地应用样式
                            if let Some(idx) = rich.toolbar_hit(x, y) {
                                if idx == crate::component::widget::rich_text::TB_IMAGE {
                                    events.push(Event::new(EventType::Image, *id).with_value(rich.pub_name.clone()));
                                } else {
                                    rich.apply_toolbar(idx);
                                }
                                self.dirty_widgets.insert(*id);
                            } else if let Some((anchor, r, c)) = rich.table_cell_at(x, y, render) {
                                // 命中表格单元格：进入单元格编辑态，清除文档选区
                                let was_focused = rich.is_focused;
                                rich.set_focused(true);
                                rich.table_focus = Some((anchor, r, c));
                                rich.clear_selection();
                                self.dirty_widgets.insert(*id);
                                if !was_focused {
                                    events.push(Event::new(EventType::Focus, *id));
                                }
                            } else {
                                rich.table_focus = None;
                                let was_focused = rich.is_focused;
                                rich.set_focused(true);
                                if rich.scrollbar_thumb_hit(x, y, render) {
                                    rich.begin_scrollbar_drag(y, render);
                                    self.dragging_widget_id = Some(*id);
                                } else {
                                    // M15·B4：已声明为可拖拽源且按下落在已有非空选区内时让位给 DnD 总线
                                    // （保留选区供拖动搬运），不启动原生「按下拖动扩展选区」，与 TextArea 同法。
                                    let dnd_take = self.draggable_ids.contains(id) && rich.press_starts_text_drag(x, y);
                                    if !dnd_take {
                                        rich.start_drag_selection(x, y, render);
                                        self.dragging_widget_id = Some(*id);
                                    }
                                }
                                self.dirty_widgets.insert(*id);
                                if !was_focused {
                                    events.push(Event::new(EventType::Focus, *id));
                                }
                            }
                        }
                    } else if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                        // Code：非只读时点击聚焦并定位光标；只读则仅滚动、不抢占编辑焦点。
                        // 滚动条滑块优先：不论只读态都起拖滑块（后续移动经拖拽链续传）。
                        if code.scrollbar_thumb_hit(x, y) {
                            code.begin_scrollbar_drag(y);
                            self.dragging_widget_id = Some(*id);
                            self.dirty_widgets.insert(*id);
                        } else {
                            let was_focused = code.is_focused;
                            if !code.readonly {
                                code.set_focused(true);
                                // M15·B4 残余：与 TextArea/Input/RichEditor 同法——已声明为可拖拽源且按下
                                // 落在已有非空选区内时让位给 DnD 总线（保留选区供拖动搬运），
                                // 不启动原生「按下拖动扩展选区」，也不动光标。
                                let dnd_take = self.draggable_ids.contains(id) && code.press_starts_text_drag(x, y);
                                if !dnd_take {
                                    code.start_drag_selection(x, y, render);
                                    self.dragging_widget_id = Some(*id);
                                    // M21·E8：点击定位后回报光标落点，供状态栏实时刷新行列。
                                    events.push(Event::new(EventType::CursorChange, *id)
                                        .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                                }
                            }
                            self.dirty_widgets.insert(*id);
                            if !was_focused && !code.readonly {
                                events.push(Event::new(EventType::Focus, *id));
                            }
                        }
                    } else if w.as_clickable().is_some() {
                        if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                            btn.is_pressed = true;
                            // 点击锁定（:clicked）：翻转选中态，再次点击取消；仅当按钮配置了
                            // :clicked 样式时视觉上有变化（未配置则渲染回退，等同于无副作用）。
                            btn.toggle_clicked();
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Click, *id));
                            // 常驻导航互斥选组：命中带 `active-group` 的按钮时，记录待处理的
                            // 组名与被点 id；循环内持有当前 widget 锁，不能跨件写入，改在循环后统一应用。
                            if let Some(g) = btn.active_group.clone() {
                                pending_active_radio = Some((g, *id));
                            }
                        }
                        // Upload（顶层）：点击上传区域自包含调起原生图片选择器并载入缩略图，标脏重绘。
                        if let Some(upload) = w.as_any_mut().downcast_mut::<crate::component::widget::upload::UploadComponent>() {
                            use crate::operation::clickable::Clickable;
                            if upload.handle_mouse_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                self.needs_full_render = true;
                            }
                        }
                        if let Some(link) = w.as_any_mut().downcast_mut::<crate::component::widget::link::Link>() {
                            if link.handle_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                events.push(Event::new(EventType::Click, *id));
                            }
                        }
                        if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                            use crate::operation::clickable::Clickable;
                            slider.handle_mouse_click(x, y);
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Change, *id).with_value(slider.event_value()));
                        }
                        if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                            use crate::operation::clickable::Clickable;
                            // S3：按下仅起始拖拽、不再发 @change（改由拖拽发 @input、抬起发 @change）。
                            // S1：未命中分隔条 → 下钻面板子件分发交互。
                            let bar_hit = splitter.handle_mouse_click(x, y);
                            if bar_hit {
                                self.dirty_widgets.insert(*id);
                            } else if splitter.hit_content_child(x, y, render) {
                                self.dirty_widgets.insert(*id);
                                self.needs_full_render = true;
                            }
                            // ③：条上折叠按钮的几何变化需即时 `@change`（不拖拽、无抬起定值）；
                            // Splitter 不自持 component.id，故由知道 id 的本注册表以顶层 id 发出
                            //（嵌套/页内的折叠已由父宿主转成带子件 id 的 pending_events）。
                            if let Some(frac) = splitter.take_collapse_change() {
                                events.push(Event::new(EventType::Change, *id).with_value(frac));
                            }
                            events.extend(splitter.take_pending_events());
                        }
                        if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                            if let Some((cy, cm, cd)) = calendar.handle_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                let date_str = format!("{}-{}-{}", cy, cm, cd);
                                events.push(Event::new(EventType::Change, *id).with_value(date_str));
                            } else {
                                self.dirty_widgets.insert(*id);
                            }
                            // 点头部 × 清除：handle_click 返回 None（不是选中），需另走 pending 通道
                            // 冒泡一次空值 @change，否则界面清空了而绑定/业务侧毫无察觉
                            if let Some(cv) = calendar.take_pending_change() {
                                events.push(Event::new(EventType::Change, *id).with_value(cv));
                            }
                        }
                        if let Some(carousel) = w.as_any_mut().downcast_mut::<crate::component::widget::carousel::Carousel>() {
                            if carousel.handle_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                events.push(Event::new(EventType::Change, *id).with_value(carousel.current_index as f64));
                            }
                        }
                        // Pagination（顶层）：卡片/跳转框均自绘命中，状态 diff 后派发
                        // @change（页码）/@sizechange（每页条数）；命中区变化需全量重绘擦除旧高亮。
                        // 每页条数为下拉模式时，点击触发按钮切换展开：展开→注册 Overlay，收起→注销。
                        if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                            use crate::operation::clickable::Clickable;
                            let before = pg.snapshot();
                            let was_expanded = pg.size_expanded;
                            if pg.handle_mouse_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                self.needs_full_render = true;
                                if pg.size_dropdown {
                                    if pg.size_expanded && !was_expanded {
                                        // 以窗口尺寸为视口定锚：面板贴底时自动上翻，不再整块掉出客户区（M54·H14）
                                        overlay_actions.push(OverlayAction::Register(pg.create_overlay_entry(*id, self.window_width, self.window_height)));
                                    } else if !pg.size_expanded && was_expanded {
                                        overlay_actions.push(OverlayAction::Unregister(*id));
                                    }
                                }
                                let after = pg.snapshot();
                                if after.page_size != before.page_size {
                                    events.push(Event::new(EventType::SizeChange, *id).with_value(after.page_size as f64));
                                }
                                if after.current != before.current {
                                    events.push(Event::new(EventType::Change, *id).with_value(after.current as f64));
                                }
                            }
                        }
                        // DatePicker：点击输入框弹出/收起日历面板（Overlay），
                        // 选中日期后收起并派发 @change（面板内交互在 Overlay 命中路径处理）
                        if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                            let action = datepicker.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::date_picker::DatePickerClickAction::Open(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::date_picker::DatePickerClickAction::Close(_) => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    if let Some(date_str) = datepicker.get_selected_date() {
                                        events.push(Event::new(EventType::Change, *id).with_value(date_str));
                                    }
                                }
                                crate::component::widget::date_picker::DatePickerClickAction::KeepExpanded(entry) => {
                                    // 切换浏览月份：以新快照重注册 Overlay，使面板刷新到新月
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::date_picker::DatePickerClickAction::Clear => {
                                    // 点 × 清除：顶层 DatePicker 输入框本身在脏集合里会被增量重绘，
                                    // 无需全量；@change 无条件派发空值
                                    events.push(Event::new(EventType::Change, *id).with_value(""));
                                }
                                crate::component::widget::date_picker::DatePickerClickAction::Ignored => {}
                            }
                        }
                        // ColorPicker：点击色块弹出/收起调色面板（Overlay），
                        // 收起时若有变化则派发 @change（面板内交互在 Overlay 命中路径处理）
                        if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                            let action = cp.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::color_picker::CpClickAction::Open(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::color_picker::CpClickAction::Close(hex) => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    self.needs_full_render = true;
                                    if let Some(hex) = hex {
                                        events.push(Event::new(EventType::Change, *id).with_value(hex));
                                    }
                                }
                                crate::component::widget::color_picker::CpClickAction::Keep(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    } else {
                                        self.overlay_dirty = true;
                                    }
                                }
                                crate::component::widget::color_picker::CpClickAction::Ignored => {}
                            }
                        }
                        // Cascader：点击输入框弹出/收起级联面板（Overlay），
                        // 选中叶子时派发 @change（面板内交互在 Overlay 命中路径处理）
                        if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                            let action = ca.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::cascader::CascaderClickAction::Open(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::cascader::CascaderClickAction::Close(path) => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    self.needs_full_render = true;
                                    if let Some(path) = path {
                                        events.push(Event::new(EventType::Change, *id).with_value(path));
                                    }
                                }
                                crate::component::widget::cascader::CascaderClickAction::Keep => {
                                    self.overlay_dirty = true;
                                }
                                crate::component::widget::cascader::CascaderClickAction::Ignored => {}
                            }
                        }
                        // TreeSelect：点击输入框弹出/收起下拉树面板（Overlay），
                        // 面板内交互在 Overlay 命中路径处理
                        if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                            let action = ts.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::tree_select::TreeSelectClickAction::Open(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::tree_select::TreeSelectClickAction::Close => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    self.needs_full_render = true;
                                }
                                crate::component::widget::tree_select::TreeSelectClickAction::Change(csv) => {
                                    if let Some(cv) = csv {
                                        events.push(Event::new(EventType::Change, *id).with_value(cv));
                                    }
                                    self.overlay_dirty = true;
                                }
                                crate::component::widget::tree_select::TreeSelectClickAction::Ignored => {}
                            }
                        }
                        // MenuBar（顶层，非 ScrollView 内）：首次点击顶级菜单 → 展开下拉 Overlay 并注册。
                        // 之后面板内选中/切换走 Overlay 命中路径（见上），点击外部收起走 2.7 分支。
                        if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                            let action = menu_bar.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::menu_bar::MenuBarClickAction::Expand(entry) => {
                                    overlay_actions.push(OverlayAction::Register(entry));
                                }
                                crate::component::widget::menu_bar::MenuBarClickAction::Collapse(handler) => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    // 全量重绘以擦除残留下拉面板
                                    self.needs_full_render = true;
                                    if let Some(h) = handler {
                                        events.push(Event::new(EventType::Click, *id).with_value(h));
                                    }
                                }
                                crate::component::widget::menu_bar::MenuBarClickAction::Ignored => {}
                            }
                        }
                        // SpeedDial：FAB 本体即常驻浮层，点击一律经 Overlay 命中路径处理（见上），
                        // 基础层不再消费 SpeedDial 点击。
                        if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>() {
                            if let Some(idx) = collapse.handle_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                // @click：点击面板标题的语义回调（携带被点击面板索引），DSL 侧以 @click="handler" 注册
                                events.push(Event::new(EventType::Click, *id).with_value(idx as f64));
                                // @change：展开/收起状态发生变化
                                events.push(Event::new(EventType::Change, *id).with_value(idx as f64));
                            }
                        }
                        if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                            if !checkbox.is_disabled {
                                let old_checked = checkbox.checked;
                                checkbox.toggle();
                                let new_checked = checkbox.checked;
                                self.dirty_widgets.insert(*id);
                                if old_checked != new_checked {
                                    events.push(Event::new(EventType::Change, *id).with_value(new_checked));
                                }
                            }
                        }
                        if let Some(switch) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                            let old_checked = switch.checked;
                            switch.toggle();
                            let new_checked = switch.checked;
                            self.dirty_widgets.insert(*id);
                            if old_checked != new_checked {
                                // 外部标签绘于胶囊 bounds 之外，增量重绘只刷新 Switch 自身区域、
                                // 无法清除上一状态留在两侧的旧标签像素（残影）。带标签时切换强制
                                // 一次全量渲染（clear + 父背景 + 重绘），杜绝旧标签残留。
                                if switch.has_external_label() {
                                    self.needs_full_render = true;
                                }
                                events.push(Event::new(EventType::Change, *id).with_value(new_checked));
                            }
                        }
                        if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                            use crate::operation::clickable::Clickable;
                            let was_expanded = select.is_expanded;
                            let old_index = select.selected_index;
                            select.handle_mouse_click(x, y);
                            self.dirty_widgets.insert(*id);
                            if was_expanded && !select.is_expanded {
                                // Select 收起，注销 Overlay
                                overlay_actions.push(OverlayAction::Unregister(*id));
                                self.select_just_collapsed = true;
                                if select.selected_index != old_index {
                                    events.push(Event::new(EventType::Change, *id).with_value(select.get_selected_value().unwrap_or("")));
                                }
                            } else if !was_expanded && select.is_expanded {
                                // Select 展开，注册 Overlay
                                let overlay = select.create_overlay_entry(*id);
                                overlay_actions.push(OverlayAction::Register(overlay));
                            }
                            // 多选：选项切换后保持展开，派发 @change 并重注册 Overlay 刷新高亮
                            if let Some(cv) = select.take_pending_change() {
                                events.push(Event::new(EventType::Change, *id).with_value(cv));
                                if select.is_expanded {
                                    let overlay = select.create_overlay_entry(*id);
                                    overlay_actions.push(OverlayAction::Register(overlay));
                                }
                            }
                        }
                        if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                            let old_index = radio.selected_index;
                            use crate::operation::clickable::Clickable;
                            if radio.handle_mouse_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                if radio.selected_index != old_index {
                                    events.push(Event::new(EventType::Change, *id).with_value(radio.get_selected_value().unwrap_or("")));
                                }
                            }
                        }
                        if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                            // 按下仅记录命中项为待提交（不即时选中/派发）；选中 + @click 延迟到
                            // 抬起后的 MouseClickEvent 经 commit_pending_list_clicks 提交——触屏
                            // 「按下拖动滚动」不产生 MouseClickEvent，故滚动不再误触条目点击。
                            list.handle_mouse_pressed(x, y);
                        }
                        if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                            if let Some(click_info) = tree.handle_mouse_pressed(x, y) {
                                let data_str = click_info.key.clone();
                                let cloned_any = tree.get_selected_cloned_any();
                                let mut event = Event::new(EventType::Click, *id)
                                    .with_item(click_info.row_index, data_str.clone());
                                if let Some(any) = cloned_any {
                                    event = event.with_item_any(any);
                                }
                                events.push(event);

                                if let Some(ref handler) = click_info.child_handler {
                                    let cloned_any2 = tree.get_selected_cloned_any();
                                    let mut child_event = Event::new(EventType::Click, *id)
                                        .with_item(click_info.row_index, data_str)
                                        .with_value(handler.clone());
                                    if let Some(any) = cloned_any2 {
                                        child_event = child_event.with_item_any(any);
                                    }
                                    events.push(child_event);
                                }
                            }
                            // Tree 展开/收起会改变可见行数，需要全量渲染避免覆盖兄弟节点
                            self.dirty_widgets.insert(*id);
                            self.needs_full_render = true;
                        }
                        if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                            // 点击时如果正在编辑，先提交编辑
                            if table.is_editing() {
                                table.commit_edit();
                            }
                            if let Some(click_info) = table.handle_mouse_pressed(x, y) {
                                let data_str = click_info.key.clone();
                                let cloned_any = table.get_selected_cloned_any();
                                let mut event = Event::new(EventType::Click, *id)
                                    .with_item(click_info.row_index, data_str.clone());
                                if let Some(any) = cloned_any {
                                    event = event.with_item_any(any);
                                }
                                events.push(event);

                                if let Some(ref handler) = click_info.child_handler {
                                    let cloned_any2 = table.get_selected_cloned_any();
                                    let mut child_event = Event::new(EventType::Click, *id)
                                        .with_item(click_info.row_index, data_str)
                                        .with_value(handler.clone());
                                    if let Some(any) = cloned_any2 {
                                        child_event = child_event.with_item_any(any);
                                    }
                                    events.push(child_event);
                                }
                            }
                            // 单元格编辑提交后收集变更发出 @change
                            if let Some((row, field, value)) = table.take_last_committed() {
                                events.push(Event::new(EventType::Change, *id)
                                    .with_item(row, format!("{}={}", field, value))
                                    .with_value(value));
                            }
                            self.dirty_widgets.insert(*id);
                            // 按在自身滚动条上：登记拖拽目标，后续移动走快速路径喂给 handle_mouse_drag
                            // （不登记则每帧走慢速路径、且拖拽态无人保持）
                            if table.is_scrollbar_dragging() {
                                self.dragging_widget_id = Some(*id);
                            }
                        }
                        // Tab handling
                        if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                            use crate::component::widget::tab::TabStripAction;
                            let old_index = tab.selected_index;
                            match tab.handle_mouse_pressed(x, y) {
                                TabStripAction::Selected(_) => {
                                    if tab.selected_index != old_index {
                                        self.dirty_widgets.insert(*id);
                                        // Tab 切换页面需要全量渲染，清除前一页的残留内容
                                        self.needs_full_render = true;
                                        let title = tab.get_selected_title().unwrap_or_default();
                                        events.push(Event::new(EventType::Change, *id)
                                            .with_item(tab.selected_index, title));
                                    }
                                }
                                // 点击 × 删除标签：已内置移除，派发 @close（携被删索引与原标题）
                                TabStripAction::Closed(idx, title) => {
                                    self.dirty_widgets.insert(*id);
                                    self.needs_full_render = true;
                                    events.push(Event::new(EventType::Close, *id).with_item(idx, title));
                                }
                                // 点击 + 新增标签：已内置追加并选中，派发 @add
                                TabStripAction::Added(idx, title) => {
                                    self.dirty_widgets.insert(*id);
                                    self.needs_full_render = true;
                                    events.push(Event::new(EventType::Add, *id).with_item(idx, title));
                                }
                                // 按下标签条溢出滚动条：登记拖拽目标，后续移动经 handle_mouse_drag 快速路径驱动
                                // （M15·B1：分屏分隔条拖拽同走此臂——is_strip_dragging() 已并列分隔条态）
                                TabStripAction::StripThumb => {
                                    self.dirty_widgets.insert(*id);
                                    self.dragging_widget_id = Some(*id);
                                }
                                // 点击标签条溢出滚动箭头：标签条已按步进滚动，仅需重绘该组件（无业务语义事件）
                                TabStripAction::Scrolled => {
                                    self.dirty_widgets.insert(*id);
                                }
                                // M15·B1：点击副栏迷你标签条主体——仅切副栏当前页（无业务语义事件）
                                TabStripAction::SplitSelected(_) => {
                                    self.dirty_widgets.insert(*id);
                                    self.needs_full_render = true;
                                }
                                // M15·B1：副栏 × 合回主栏——子树重排需整屏重绘；主栏选中页随之落到合回项，变了则派发 @change
                                TabStripAction::SplitMerged(_split_index, new_main) => {
                                    self.dirty_widgets.insert(*id);
                                    self.needs_full_render = true;
                                    if tab.selected_index != old_index {
                                        let title = tab.get_selected_title().unwrap_or_default();
                                        events.push(Event::new(EventType::Change, *id)
                                            .with_item(new_main, title));
                                    }
                                }
                                TabStripAction::Ignored => {
                                    // 点击内容区：先试本 Tab 的分栏路由（主/副栏各自命中与滚动折算），
                                    // 未命中处理器则仍把点击交内容组件自理（与历史行为一致）
                                    if let Some(handler_name) = tab.handle_content_click(x, y) {
                                        self.dirty_widgets.insert(*id);
                                        if !handler_name.is_empty() {
                                            // 有 @click handler，生成 Click 事件
                                            let event = Event::new(EventType::Click, *id)
                                                .with_value(handler_name);
                                            events.push(event);
                                        }
                                    }
                                    // M15·C2：页内 Code 按下起拖选——登记本 Tab 为拖拽目标，
                                    // 后续移动经快速路径转发页内拖选（与 Table 内滚条拖拽同法）。
                                    if tab.is_inner_code_dragging() {
                                        self.dragging_widget_id = Some(*id);
                                    }
                                    // M16：回收页内子件按下时冒泡的语义事件（Splitter 条上折叠按钮 @change 等）
                                    events.extend(tab.take_pending_events());
                                }
                            }
                        }
                        // ScrollView handling: 转发点击到内容组件
                        // 滚动条"外挂"窗口最右边缘，命中范围扩展到滚动条带
                        if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                            scroll.viewport_width = self.window_width;
                            if scroll.is_inside(x, y) || scroll.is_in_scrollbar_zone(x, y) {
                                if let Some(handler_name) = scroll.handle_content_click(x, y, &self.draggable_ids, render) {
                                    self.dirty_widgets.insert(*id);
                                    if !handler_name.is_empty() {
                                        let event = Event::new(EventType::Click, *id)
                                            .with_value(handler_name);
                                        events.push(event);
                                    }
                                }
                                // 收集内部 Slider 按下冒泡的 @change 等语义事件
                                events.extend(scroll.take_pending_events());
                                // 内部 Table 按下了自带滚动条 / 内部 Scene3D 进入 orbit 拖拽态 /
                                // 内部 Splitter（含嵌套层）按下了分隔条：登记本 ScrollView 为拖拽目标，
                                // 后续移动经快速路径的 handle_content_drag 转发给内部组件
                                if scroll.is_inner_scrollbar_dragging() || scroll.is_inner_orbit_dragging() || scroll.is_inner_swipe_dragging()
                                    || scroll.is_inner_splitter_dragging() {
                                    self.dragging_widget_id = Some(*id);
                                }
                                // 收集 ScrollView 内部 Select 冒泡的 Overlay 请求到循环外的容器
                                // （循环持有 self.widgets 借用，不能在此调用 self.register_overlay）
                                for req in scroll.take_pending_overlay() {
                                    match req {
                                        crate::component::widget::scrollview::InnerSelectOverlayReq::Register(entry) => {
                                            let sid = entry.source_id;
                                            let inner = scroll.find_widget_by_id(sid);
                                            scroll_inner_regs.push((sid, inner, entry));
                                        }
                                        crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) => {
                                            scroll_inner_unregs.push(sid);
                                        }
                                    }
                                }
                            }
                        }
                        // Dialog handling
                        // M34·H2 作用域内跳过本臂：本臂只转 chrome，子件已被同一轮通用链直接消费。
                        if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                            if dialog.is_visible && self.host_scope.is_none() {
                                let result = dialog.handle_mouse_click(x, y, render);
                                // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                                events.extend(dialog.take_pending_events());
                                if let Some(_) = result {
                                    // Dialog closed
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    let result_str = match dialog.result {
                                        crate::component::widget::dialog::DialogResult::Confirm => "confirm",
                                        crate::component::widget::dialog::DialogResult::Cancel => "cancel",
                                        crate::component::widget::dialog::DialogResult::Close => "close",
                                        _ => "close",
                                    };
                                    events.push(Event::new(EventType::Click, *id).with_value(result_str.to_string()));
                                    // 额外派发语义化事件 @confirm / @cancel / @close
                                    let close_evt = match dialog.result {
                                        crate::component::widget::dialog::DialogResult::Confirm => EventType::Confirm,
                                        crate::component::widget::dialog::DialogResult::Cancel => EventType::Cancel,
                                        _ => EventType::Close,
                                    };
                                    events.push(Event::new(close_evt, *id));
                                } else if dialog.is_dragging || dialog.is_visible {
                                    let overlay = dialog.create_overlay_entry(*id, self.window_width, self.window_height);
                                    overlay_actions.push(OverlayAction::Register(overlay));
                                }
                            }
                        }
                        // Drawer handling
                        // M34·H2 作用域内跳过本臂（同 Dialog）：不跳过的话 `handle_mouse_click` 里的
                        // `hit_content_child` 会把刚被子件消费掉的点击再吞一次，遮罩点击还可能误关抽屉。
                        if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                            if drawer.is_visible && self.host_scope.is_none() {
                                let result = drawer.handle_mouse_click(x, y, render);
                                // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                                events.extend(drawer.take_pending_events());
                                if let Some(_) = result {
                                    // Drawer closed：注销 Overlay 并派发 @click(value="close") + 语义化 @close
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    events.push(Event::new(EventType::Click, *id).with_value("close".to_string()));
                                    events.push(Event::new(EventType::Close, *id));
                                } else if drawer.is_visible {
                                    // M34·H2 同 Overlay 臂：只需重绘，不重注册条目
                                    self.overlay_dirty = true;
                                }
                            }
                        }
                        // FloatLayout handling（非模态悬浮窗，按下直穿此路径，点面板外不关闭）
                        if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                            if fl.is_visible {
                                let _hit = fl.handle_mouse_click(x, y, render);
                                // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                                events.extend(fl.take_pending_events());
                                if fl.is_visible {
                                    let overlay = fl.create_overlay_entry(*id, self.window_width, self.window_height);
                                    overlay_actions.push(OverlayAction::Register(overlay));
                                }
                            }
                        }
                        // Popup handling
                        if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                            if popup.is_visible {
                                popup.handle_mouse_click(x, y);
                                if !popup.is_visible {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                } else {
                                    let overlay = popup.create_overlay_entry(*id, self.window_width, self.window_height);
                                    overlay_actions.push(OverlayAction::Register(overlay));
                                }
                            }
                        }
                        // Badge handling: 转发点击到内部子组件（如包裹的 Button），
                        // 事件以子组件的 component.id 派发，callback_handlers 中按该 id 注册过 @click
                        if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                            if let Some(child_id) = badge.handle_content_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                events.push(Event::new(EventType::Click, child_id));
                            }
                        }
                        // M22·B4① 同一入口的第二处收口：自定义组件若顺手实现了 `Clickable`
                        //（`as_clickable().is_some()`），它会落进本臂而**够不到**下面的通用兜底臂，
                        // 于是「实现了操作 trait 反而丢掉 @click 派发」。故此处无条件试探通用钩子：
                        // 内置可点击组件都未覆写 `on_mouse_press`（默认 false）→ 本试探零副作用；
                        // 入围门已由 `as_clickable()` 建立，无需再叠 `is_interactive()`。
                        if w.on_mouse_press(x, y) {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Click, *id));
                        }
                    } else if w.is_interactive() {
                        // M22·B4① 通用按下兜底臂：上面各臂全部按内置具体类型 downcast，应用侧自定义
                        // 组件一条都不匹配 → 它在 `.ui` 里写的 `@click` 原先永无派发机会。
                        // 此处以「能力位 + 通用钩子」收口：组件自述已消费（返回 true）即标脏并按本 id
                        // 派发 Click（与 Button 同语义：按下即派发）。内置组件未覆写 on_mouse_press
                        //（默认 false）→ 不进任何可见变化，零回归。
                        if w.on_mouse_press(x, y) {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Click, *id));
                        }
                    }
                }
            }
        }
        // 常驻导航互斥选组：把本轮命中的 `active-group` 单选落定（清同组其它 is_active、置被点者）。
        if let Some((group, clicked_id)) = pending_active_radio {
            self.apply_active_radio(&group, clicked_id);
        }
        // 延迟执行 Overlay 操作
        for action in overlay_actions {
            match action {
                OverlayAction::Register(entry) => self.register_overlay(entry),
                OverlayAction::Unregister(id) => self.unregister_overlay(id),
            }
        }
        // 应用 ScrollView 内部 Select 冒泡的 Overlay 注册/注销请求
        for (sid, inner, entry) in scroll_inner_regs {
            if let Some(inner) = inner {
                self.overlay_inner_sources.insert(sid, inner);
            }
            self.register_overlay(entry);
        }
        for sid in scroll_inner_unregs {
            self.overlay_inner_sources.remove(&sid);
            self.unregister_overlay(sid);
        }

        // M10·SwipeLayout：命中条目时进入拖拽状态机。handle_mouse_press 内部判定行命中/已展开收起，
        // 并在开始拖拽时将状态置为 Dragging——此时登记为拖拽目标，后续移动经 handle_mouse_drag、
        // 抬起经 handle_mouse_release 驱动状态机（跟手 + 松手回弹/吸附）。
        if self.dragging_widget_id.is_none() {
            for (id, widget) in self.widgets.iter() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>() {
                        let inside = x >= swipe.x && x <= swipe.x + swipe.width
                            && y >= swipe.y && y <= swipe.y + swipe.height;
                        if inside {
                            if swipe.handle_mouse_press(x, y) {
                                self.dirty_widgets.insert(*id);
                            }
                            if matches!(swipe.state, crate::component::widget::swipe_layout::SwipeState::Dragging { .. }) {
                                self.dragging_widget_id = Some(*id);
                            }
                            break;
                        }
                    }
                }
            }
        }

        // MouseArea（仿 QML MouseArea）通用鼠标交互：**优先于 Canvas** 判定按下。MouseArea 是
        // 专职拦截鼠标的透明交互覆盖层，与底层 Canvas 叠于同一矩形时应由它先捕获（正是 QML 把
        // MouseArea 叠加在内容之上做手势热区的用法）。命中区域矩形即派发 @mousedown（值为区域
        // 局部坐标 "x,y"），并登记为拖拽目标，随后移动经 handle_mouse_drag 转 @mousedrag、抬起经
        // handle_mouse_release 转 @mouseup + @click。区域自身保持近似无状态（仅记录按下态）。
        if self.dragging_widget_id.is_none() {
            for (id, widget) in self.widgets.iter() {
                let hit = if let Ok(mut w) = widget.lock() {
                    w.as_any_mut()
                        .downcast_mut::<crate::component::widget::mouse_area::MouseArea>()
                        .and_then(|a| a.try_press(x, y))
                } else {
                    None
                };
                if let Some((lx, ly)) = hit {
                    self.dragging_widget_id = Some(*id);
                    events.push(Event::new(EventType::MouseDown, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                    break;
                }
            }
        }

        // Canvas 通用鼠标交互：仅当上面的 MouseArea 未抢占按下（dragging_widget_id 仍为空）时，
        // 命中画布矩形才派发 @mousedown（值为画布局部坐标 "x,y"）并登记为拖拽目标。二者重叠时优先
        // MouseArea（见上），纯 Canvas 页面（无 MouseArea）行为不变。框选/平行尺等交互语义完全由
        // 应用层回调据此坐标自行实现，Canvas 组件本身保持无状态。
        if self.dragging_widget_id.is_none() {
            for (id, widget) in self.widgets.iter() {
                let hit = if let Ok(w) = widget.lock() {
                    w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>()
                        .filter(|c| x >= c.x && x <= c.x + c.width && y >= c.y && y <= c.y + c.height)
                        .map(|c| (x - c.x, y - c.y))
                } else {
                    None
                };
                if let Some((lx, ly)) = hit {
                    self.dragging_widget_id = Some(*id);
                    events.push(Event::new(EventType::MouseDown, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                    break;
                }
            }
        }

        // D2：顶层 Scene3D 轨道拖拽旋转——未被 MouseArea/Canvas 抢占按下时尝试命中。
        // begin_orbit_drag 内部先校验 orbit 开启与视口矩形，未开启零副作用；登记拖拽
        // 目标后，移动经 handle_mouse_drag 快速路径喂 orbit_drag 增量，抬起结束并清除目标。
        #[cfg(feature = "3d")]
        if self.dragging_widget_id.is_none() {
            for (id, widget) in self.widgets.iter() {
                let hit = if let Ok(mut w) = widget.lock() {
                    w.as_any_mut()
                        .downcast_mut::<crate::component::widget::scene3d::Scene3D>()
                        .map(|s3d| s3d.begin_orbit_drag(x, y))
                        .unwrap_or(false)
                } else {
                    false
                };
                if hit {
                    self.dragging_widget_id = Some(*id);
                    break;
                }
            }
        }

        // D3：orbit 关闭态记录拾取按下坐标（抬起时射线拾取命中实体名派发 @click）。
        // orbit 开启时按下已被 begin_orbit_drag 登记为拖拽，不走拾取路径（避免扰动轨道相机）。
        #[cfg(feature = "3d")]
        if self.dragging_widget_id.is_none() {
            for (_id, widget) in self.widgets.iter() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(s3d) = w.as_any_mut()
                        .downcast_mut::<crate::component::widget::scene3d::Scene3D>()
                    {
                        if !s3d.orbit_enabled {
                            s3d.note_pick_press(x, y);
                        }
                    }
                }
            }
        }

        // M15 A2 拖拽总线：命中可拖拽源（A3 声明 draggable 才会命中）→登记待拖候选。
        // 实际 DragStart 越过阈值后经 handle_mouse_drag 发出；无源时 hit_draggable 返回 None，零影响。
        self.drag_begin_at(x, y);

        // M33·K1 鼠标命中可聚焦件 → 中心焦点指针跟随该件，使随后 Tab 从此件续遍历；
        // 落在非可聚焦件/空白处 → 归 None（开头清焦点已置 None，此处按几何命中回填）。
        self.focused_id = self.focus_id_hit_in_chain(x, y);

        // M33·K2 模态协调（末尾）：本次点击若直接隐了浮层（mask/× 点击 → `dialog.hide()` 使 is_visible=false），
        // 此处弹帧并归还 opener 焦点（覆盖上方几何回填）。
        self.sync_modal_frames();

        events

    }

    /// 互斥选组单选：把组 `group` 内除 `clicked_id` 外的 Button 全部置 `is_active=false`，
    /// `clicked_id` 置 `true`，并对发生变化的 widget 标脏。由 handle_mouse_click 命中带
    /// `active-group` 的按钮后在循环外调用（避免持锁跨件写入死锁）。
    pub fn apply_active_radio(&mut self, group: &str, clicked_id: u64) {
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if btn.active_group.as_deref() == Some(group) {
                        let want = *id == clicked_id;
                        if btn.is_active != want {
                            btn.is_active = want;
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }
            }
        }
    }

    /// 按 `active-value` 编程式设置选组高亮：组 `group` 内 `active_value == key` 的 Button 置
    /// `is_active=true`、其余置 `false` 并标脏。供常驻导航层同步「当前内容视图」对应项高亮。
    /// 命中到 `key` 返回 true；组内无匹配 key 返回 false（不做任何修改）。
    pub fn set_active_by_key(&mut self, group: &str, key: &str) -> bool {
        let mut found = false;
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if btn.active_group.as_deref() == Some(group) {
                        let want = btn.active_value.as_deref() == Some(key);
                        if want {
                            found = true;
                        }
                        if btn.is_active != want {
                            btn.is_active = want;
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }
            }
        }
        found
    }

    /// 只读探测：本注册表内是否存在属于 `group` 选组、且 `active_value == key` 的按钮。
    ///
    /// 供常驻层多例高亮（M18·D3）做**成员资格守卫**——[`set_active_by_key`] 会把该 registry 内
    /// 所有同组按钮按「是否等于 key」整体设值，施加到一条不含该 key 的 rail 上会清空其当前高亮。
    /// 故同步前先用本函数判定「这条 rail 是否真的拥有该高亮项」，只对有者施加，使各 rail 高亮互不污染。
    pub fn has_active_key(&self, group: &str, key: &str) -> bool {
        self.widgets.values().any(|widget| {
            widget
                .lock()
                .ok()
                .and_then(|w| {
                    w.as_any()
                        .downcast_ref::<crate::component::widget::button::Button>()
                        .map(|btn| {
                            btn.active_group.as_deref() == Some(group)
                                && btn.active_value.as_deref() == Some(key)
                        })
                })
                .unwrap_or(false)
        })
    }

    /// 快照各互斥选组（`active-group`）当前选中项，产出 `(group, active-value)` 列表，供整树重建前回注。
    ///
    /// 存在理由：`is_active` 既不在模型侧也不在绑定表里——它是 [`Button`](crate::component::widget::button::Button)
    /// 的 `#[bind(skip)]` 字段（不参与数据绑定），初值只在工厂臂由 DSL 静态 `active: true` 烘出。而点击选组
    /// 按钮 → 业务回调改模型字段 → 属性绑定同步 → `hidden:` 等变更走 [`build_widgets_for_view_sync`] 整树重建
    /// ⇒ 新实例又按 DSL 初值把高亮打回第一项（表现为「内容切过去了、高亮没切」）。重建回注清单里的滚动偏移、
    /// Select 选中项都是同一类「只活在 widget 实例里」的运行期态，选组高亮此前被漏掉。
    ///
    /// 口径与 [`Self::apply_active_radio`] 严格同源（同一 `self.widgets` 遍历、同一 `active_group`/`active_value`
    /// 判据）：radio 写得着的项，快照必然抓得到。未声明 `active-value` 的 active 项不入快照——没有可按值找回的
    /// key，只能交给 DSL 初值（此类项的重建复原本就依赖 DSL，不属本函数能力范围）。
    pub fn get_all_active_selections(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(btn) = w.as_any().downcast_ref::<crate::component::widget::button::Button>() {
                    if btn.is_active {
                        if let (Some(group), Some(value)) =
                            (btn.active_group.as_deref(), btn.active_value.as_deref())
                        {
                            out.push((group.to_string(), value.to_string()));
                        }
                    }
                }
            }
        }
        // 排序只为让「DSL 给同组误写了多条 active」这种畸形输入有确定结果（重建回注时后者覆盖前者）。
        // 正常单选态下同组至多一条，排序是空操作。
        out.sort();
        out
    }

    /// 重建后回注互斥选组高亮。
    ///
    /// **必须**带 [`Self::has_active_key`] 成员资格守卫，不能裸调 [`Self::set_active_by_key`]：后者按
    /// 「`active_value` 是否等于 key」整体设值，key 在新树里不存在时它仍会把整组全部清零（尽管返回 false）。
    /// 于是热重载一旦改了 `active-value` 文案，无守卫的回注会让高亮**整体消失**——比退回 DSL 初值更糟。
    /// 有守卫则退化为「新树没这项就不动它」，与常驻层高亮同步（`sync_persistent_active`）同一口径。
    pub fn restore_active_selections(&mut self, entries: &[(String, String)]) {
        for (group, value) in entries {
            if self.has_active_key(group, value) {
                self.set_active_by_key(group, value);
            }
        }
    }

    /// 复位所有 List（顶层独立 + ScrollView 内嵌套）的待提交点击。由 handle_mouse_click
    /// 在每次按下起始处调用，保证只有本轮按下的 List 会持有 pending。
    pub fn reset_all_list_pending(&mut self) {
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    list.cancel_pending_press();
                } else if let Some(sv) =
                    w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                {
                    sv.cancel_pending_list_presses();
                }
            }
        }
    }

    /// 抬起提交：对所有仍持有 pending 的 List 落定选中并生成 @click，返回收集到的事件。
    /// 由 app.rs 处理 `MouseClickEvent`（触屏仅轻点、桌面按下即发）时调用。顶层 List 用其
    /// registry id；ScrollView 内嵌套 List 经容器提交（子件 dirty 由容器内部登记）。
    pub fn commit_pending_list_clicks(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    if list.has_pending_press() {
                        events.extend(list.build_pending_click_events(*id));
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(sv) =
                    w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                {
                    let before = events.len();
                    events.extend(sv.commit_pending_list_clicks());
                    // 内层 List 的选中变化只在容器内部登记了脏子件；容器自身不标脏时 registry
                    // 不会重绘该 ScrollView，选中高亮就停在上一次点击的行（旧选中行残留），
                    // 必须把容器一并标脏，让本次点击当帧就重绘。
                    if events.len() > before {
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
        events
    }

    /// M15 A2：设置某组件的内部拖拽（DnD）能力位。A3 DSL 经 `create_widget`（静态字面量）
    /// 与 `set_attr`（运行期 `{{}}`）**两处都接**调用——`draggable` 使其成为可拖拽源、
    /// `drop-target` 使其成为放置落点（遵循 ReadMe §11.3 双路径铁律）。
    pub fn set_drag_caps(&mut self, id: u64, draggable: bool, drop_target: bool) {
        self.set_draggable(id, draggable);
        // M15·B1/B2：DSL 侧的 `drop-target` 缺省与显式写 `false` 在静态字面量里同为 `false`
        //（`truthy()` 对缺失属性返回 false），故这里把 `false` 理解为「未声明」：同源重排类
        // 组件（[`Widget::dnd_self_target_default`]）的自身落点位由 `set_draggable` 按组件
        // 声明登记，此处**不得回收**，否则「只写 `draggable: true` 即得拖动换序/分屏」的
        // 零 DSL 能力会被吞掉。非同源类组件仍按旧语义回收，与运行期路径保持一致。
        if drop_target || !self.is_dnd_self_target(id) {
            self.set_drop_target(id, drop_target);
        }
    }

    /// M15·B1/B2：读取组件是否声明「拖起自身项即可作为自身落点」（供能力位登记复用）。
    ///
    /// M15·C0：改用 [`dnd_widget`](Self::dnd_widget) 取组件——同源重排类组件（List/Tree/Tab）常躺在
    /// ScrollView/Tab 内容里（不在顶层 map），若只查顶层，其「自身默认落点」位就登不上，
    /// 只写 `draggable: true` 的零 DSL 重排在内层完全失效。
    fn is_dnd_self_target(&self, id: u64) -> bool {
        self.dnd_widget(id)
            .and_then(|(w, _)| w.lock().ok().map(|ww| ww.dnd_self_target_default()))
            .unwrap_or(false)
    }

    /// M15 A3：单独设置可拖拽源位（运行期 `draggable` 绑定经 `set_widget_attr` 拦截调用）。
    ///
    /// M15·B1/B2：若该组件声明了 [`Widget::dnd_self_target_default`]（List/Tree/Table/Tab 等
    /// 同源重排/分屏类），`draggable: true` 自动同时登记为自身落点——DSL 只写一条即可拖。若为 false
    /// 则同时收回落点位（保持与显式 `drop-target` 独立声明时的语义一致：只翻自身默认能力）。
    pub fn set_draggable(&mut self, id: u64, v: bool) {
        if v {
            self.draggable_ids.insert(id);
        } else {
            self.draggable_ids.remove(&id);
        }
        let self_target = self.is_dnd_self_target(id);
        if self_target {
            if v {
                self.drop_target_ids.insert(id);
            } else {
                self.drop_target_ids.remove(&id);
            }
        }
    }

    /// M15 A3：单独设置放置落点位（运行期 `drop-target` 绑定经 `set_widget_attr` 拦截调用）。
    pub fn set_drop_target(&mut self, id: u64, v: bool) {
        if v { self.drop_target_ids.insert(id); } else { self.drop_target_ids.remove(&id); }
    }

    /// M15·C3：登记（或取消）某组件为**常驻层把手**——拖它就是为了改该层的停靠位/条带厚度。
    ///
    /// `ui_name` 空串视为「取消把手登记」（仍保留其原有 draggable 位，因为把手能力与 draggable
    /// 是两个独立声明）。登记后自动同时置可拖位：把手无需再重复写 `draggable: true`（与
    /// [`Widget::dnd_self_target_default`] 类组件「只写一条即得拖」的同源哲学）。
    pub fn set_layer_handle(&mut self, id: u64, ui_name: &str, mode: crate::ui::persistent_layer::LayerHandleMode) {
        let name = ui_name.trim();
        if name.is_empty() {
            self.layer_handles.remove(&id);
            return;
        }
        self.layer_handles.insert(id, (name.to_string(), mode));
        self.draggable_ids.insert(id);
    }

    /// M15·C3 取走并清空本次拖拽排出的「改停靠位/改厚度」请求（与 [`take_dnd_reorder`] 同样需在
    /// 抬起收尾后、跳出锁区前由 app 读出，随后走与 resize 同源的整树重排）。
    pub fn take_dnd_layer(&mut self) -> Option<crate::ui::persistent_layer::LayerDragRequest> {
        self.dnd_layer_pending.take()
    }

    /// 命中面积最小的可拖拽源（便于命中嵌套容器内的源）。
    fn hit_draggable(&self, x: f32, y: f32) -> Option<u64> {
        self.hit_smallest_in(&self.draggable_ids, x, y)
    }

    /// 命中面积最小的放置落点。
    fn hit_drop_target(&self, x: f32, y: f32) -> Option<u64> {
        self.hit_smallest_in(&self.drop_target_ids, x, y)
    }

    /// M15·C0 按 id 取组件：顶层优先；取不到则逐个询问声明了内层缓存的容器（[`Widget::dnd_inner_find`]）。
    /// 返回 `(指针, 坐标折算量 (dx,dy))`——顶层恒为 `(0,0)`，内层沿用 `drag_inner_hit` 的折算约定。
    fn dnd_widget(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        if let Some(w) = self.widgets.get(&id) {
            return Some((w.clone(), (0.0, 0.0)));
        }
        for host in self.widgets.values() {
            if let Ok(hw) = host.lock() {
                if let Some(found) = hw.dnd_inner_find(id) {
                    return Some(found);
                }
            }
        }
        None
    }

    /// M15·C0 组件 `id` 的**屏幕矩形** `(x, y, w, h)`：内层子件按其滚动偏移折算回屏幕。
    fn dnd_screen_rect(&self, id: u64) -> Option<(f32, f32, f32, f32)> {
        let (w, (dx, dy)) = self.dnd_widget(id)?;
        let ww = w.lock().ok()?;
        let (x, y) = ww.get_position();
        let (pw, ph) = ww.get_size();
        Some((x - dx, y - dy, pw, ph))
    }

    /// M15·C0 公开门面：按 id 取组件（顶层 + 容器内层），供工厂侧模型回写/类型判定使用。
    /// 返回 `(指针, 坐标折算量)`；未命中返回 `None`。
    pub fn get_any(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        self.dnd_widget(id)
    }

    /// M15·B1/B2 解析注册落点：先看**拖拽源自身**是否独占该坐标的落点区
    /// （[`Widget::owns_drag_drop_zone`]，如 Tab 标签拖向自己内容区四缘分屏）；
    /// 命中则源胜出（不被内层 `drop-target` 子件抢走），否则走常规最小面积命中。
    ///
    /// 仅当被拖项由顶层组件**自身**持有（如 Tab 标签头）才启用独占：源为内层子件（Tab 页面里的
    /// List 行）时不介入，行级落点仍归内层，否则外层容器会吞掉内层重排。
    fn drop_target_for(&self, x: f32, y: f32) -> Option<u64> {
        let src = self.drag.source_id()?;
        let top_owned = match &self.drag_source_owner {
            Some((_, sp, _)) => self
                .widgets
                .get(&src)
                .map(|t| std::sync::Arc::ptr_eq(sp, t))
                .unwrap_or(false),
            None => true,
        };
        if !top_owned {
            return self.hit_drop_target(x, y);
        }
        let owns = self
            .widgets
            .get(&src)
            .and_then(|w| w.lock().ok().map(|ww| ww.owns_drag_drop_zone(x, y)))
            .unwrap_or(false);
        if owns {
            return Some(src);
        }
        self.hit_drop_target(x, y)
    }

    /// 命中包含 (x,y) 且面积最小的**任意**顶层组件 id（不限可拖/可放声明）：供 M15·B1/B2
    /// 零 DSL 同源接管从顶层下钻到内部行级子件（如 ScrollView/Tab 页面里的 List）。
    fn hit_any_widget(&self, x: f32, y: f32) -> Option<u64> {
        let mut best: Option<(u64, f32)> = None;
        for (id, w) in self.widgets.iter() {
            if let Ok(ww) = w.lock() {
                let (wx, wy) = ww.get_position();
                let (pw, ph) = ww.get_size();
                if pw <= 0.0 || ph <= 0.0 {
                    continue;
                }
                if x >= wx && x <= wx + pw && y >= wy && y <= wy + ph {
                    let area = pw * ph;
                    if best.map(|(_, a)| area < a).unwrap_or(true) {
                        best = Some((*id, area));
                    }
                }
            }
        }
        best.map(|(id, _)| id)
    }

    /// 在 `ids` 中命中包含 (x,y) 且面积最小的组件 id（先取矩形命中的最小者，倾向内层落点）。
    ///
    /// M15·C0：矩形统一经 [`dnd_screen_rect`](Self::dnd_screen_rect) 取得——顶层组件直用其矩形，
    /// 容器内层子件（ScrollView/Tab 内容里声明 `draggable`/`drop-target` 的 List/Tree/Tab 等）
    /// 则按宿主的滚动偏移折算，故内层声明不再需宿主也声明能力位才能起拖/接落。
    /// 零尺寸（尚未布局 / 已回收）的 id 不参与命中，否则面积 0 会赢下「最小面积」判定。
    fn hit_smallest_in(&self, ids: &HashSet<u64>, x: f32, y: f32) -> Option<u64> {
        let mut best: Option<(u64, f32)> = None;
        for &id in ids {
            let Some((wx, wy, pw, ph)) = self.dnd_screen_rect(id) else { continue };
            if pw <= 0.0 || ph <= 0.0 {
                continue;
            }
            if x >= wx && x <= wx + pw && y >= wy && y <= wy + ph {
                let area = pw * ph;
                if best.map(|(_, a)| area < a).unwrap_or(true) {
                    best = Some((id, area));
                }
            }
        }
        best.map(|(id, _)| id)
    }

    /// 解析顶层组件 `top_id` 在窗口绝对坐标 (x,y) 的**行级源命中**：优先自身 `hit_drag_item`；
    /// 若为容器（`has_drag_inner`）则下钻内部命中子件，按其偏移 (dx,dy) 折算到内容空间再取行级。
    /// 返回 `(行索引, 文本, 行矩形(组件自身空间), 完整数据)`。
    fn resolve_drag_item(
        &self,
        top_id: u64,
        x: f32,
        y: f32,
    ) -> Option<(usize, String, (f32, f32, f32, f32), Option<Box<dyn std::any::Any + Send + Sync>>)> {
        // M15·C0：`top_id` 可以是顶层组件，也可以是容器内层子件（后者先按宿主偏移折算）。
        let (w, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        let ww = w.lock().ok()?;
        if let Some((i, t, r)) = ww.hit_drag_item(sx, sy) {
            return Some((i, t, r, ww.drag_item_any(i)));
        }
        if ww.has_drag_inner() {
            if let Some((_iid, inner, (dx, dy))) = ww.drag_inner_hit(sx, sy) {
                if let Ok(iw) = inner.lock() {
                    if let Some((i, t, r)) = iw.hit_drag_item(sx + dx, sy + dy) {
                        return Some((i, t, r, iw.drag_item_any(i)));
                    }
                }
            }
        }
        None
    }

    /// 解析顶层落点 `top_id` 在 (x,y) 的**插入行索引**（自身优先，容器下钻内部子件并按偏移折算）。
    fn resolve_drop_index(&self, top_id: u64, x: f32, y: f32) -> Option<usize> {
        let (w, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        let ww = w.lock().ok()?;
        if let Some(idx) = ww.drop_index_at(sx, sy) {
            return Some(idx);
        }
        if ww.has_drag_inner() {
            if let Some((_iid, inner, (dx, dy))) = ww.drag_inner_hit(sx, sy) {
                if let Ok(iw) = inner.lock() {
                    if let Some(idx) = iw.drop_index_at(sx + dx, sy + dy) {
                        return Some(idx);
                    }
                }
            }
        }
        None
    }

    /// 解析顶层落点 `top_id` 在 (x,y) 的插入位，返回 `(插入索引, 屏幕坐标插入线矩形)`。
    /// 组件报告的矩形处于其自身（内容）空间，下钻时按容器偏移 (dx,dy) 折算回屏幕（减去偏移）。
    /// 无行级插入位时返回 `None`（整块接收，不画线）。
    fn resolve_drop_hint(&self, top_id: u64, x: f32, y: f32) -> Option<(usize, (f32, f32, f32, f32))> {
        let (w, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        let ww = w.lock().ok()?;
        if let Some(idx) = ww.drop_index_at(sx, sy) {
            let rect = ww.drag_insert_rect(idx);
            // 顶层组件自身空间的矩形需减自身偏移才是屏幕坐标（内层子件需减去宿主偏移）。
            return rect.map(|r| (idx, (r.0 - ox, r.1 - oy, r.2, r.3)));
        }
        if ww.has_drag_inner() {
            if let Some((_iid, inner, (dx, dy))) = ww.drag_inner_hit(sx, sy) {
                if let Ok(iw) = inner.lock() {
                    if let Some(idx) = iw.drop_index_at(sx + dx, sy + dy) {
                        // 内容空间矩形 → 屏幕坐标：减去容器滚动偏移（连同外层宿主偏移）。
                        if let Some((rx, ry, rw, rh)) = iw.drag_insert_rect(idx) {
                            return Some((idx, (rx - dx - ox, ry - dy - oy, rw, rh)));
                        }
                        return Some((idx, (0.0, 0.0, 0.0, 0.0)));
                    }
                }
            }
        }
        None
    }

    /// 对组件 `id`（或其下钻内部命中子件）执行边缘自动滚动，返回是否发生滚动（需重绘）。
    fn edge_scroll(&mut self, id: u64, x: f32, y: f32) -> bool {
        // 先取该组件自身能否滚；否则释放锁后再取内部子件（避免持锁跨件加锁）。
        let (widget, (ox, oy)) = match self.dnd_widget(id) {
            Some(found) => found,
            None => return false,
        };
        let (sx, sy) = (x + ox, y + oy);
        let inner: Option<(WidgetPtr, (f32, f32))> = match widget.lock() {
            Ok(mut ww) => {
                if ww.drag_edge_scroll(sx, sy) {
                    return true;
                }
                if ww.has_drag_inner() {
                    ww.drag_inner_hit(sx, sy).map(|(_, p, off)| (p, off))
                } else {
                    None
                }
            }
            Err(_) => None,
        };
        if let Some((p, (dx, dy))) = inner {
            if let Ok(mut iw) = p.lock() {
                if iw.drag_edge_scroll(sx + dx, sy + dy) {
                    return true;
                }
            }
        }
        false
    }

    /// M15·B1/B2 解析**实际拥有被拖项的组件**：顶层自身 `hit_drag_item` 命中则为顶层，
    /// 否则下钻内部子件（`drag_inner_hit`）并按其偏移折算。返回 `(id, 组件指针, (dx, dy))`，
    /// `dx/dy` 为「窗口坐标 → 该组件自身空间」的折算量（顶层恒为 `(0,0)`）。
    ///
    /// M15·C0：起拖源本身就可以是内层子件（`hit_draggable` 现已能直接命中它）——此时无需再
    /// 从宿主下钻，按已解析的偏移直接验证自身行级命中即可。
    fn resolve_drag_source_widget(&self, top_id: u64, x: f32, y: f32) -> Option<(u64, WidgetPtr, (f32, f32))> {
        let (w, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        {
            let ww = w.lock().ok()?;
            if ww.hit_drag_item(sx, sy).is_some() {
                return Some((top_id, w.clone(), (ox, oy)));
            }
        }
        let ww = w.lock().ok()?;
        if ww.has_drag_inner() {
            if let Some((iid, inner, (dx, dy))) = ww.drag_inner_hit(sx, sy) {
                let ok = inner.lock().ok().map(|iw| iw.hit_drag_item(sx + dx, sy + dy).is_some()).unwrap_or(false);
                if ok {
                    // 内层命中子的折算量需叠加外层宿主偏移（多层嵌套时逐层累加）。
                    return Some((iid, inner, (dx + ox, dy + oy)));
                }
            }
        }
        None
    }

    /// M15·B1/B2 解析落点上**实际处理放置的组件**：默认取顶层落点自身；若该落点为容器且其下钻
    /// 命中的内部子件是行级落点（`drop_index_at` 有值），则区分两种情形：
    /// - 拖拽源就是该内部子件（Tab 页面里的 List 行重排）→ 由内层处理；
    /// - 拖拽源是容器自身（Tab 标签头）→ 仍由顶层处理（否则分屏落点会被内层抢走）。
    /// 返回 `(id, 处理组件指针, 自身空间 x, 自身空间 y)`。
    fn resolve_dnd_handler(&self, top_id: u64, x: f32, y: f32) -> Option<(u64, WidgetPtr, f32, f32)> {
        // M15·C0：落点 id 可能是内层子件（不再只限于顶层 map），先折算坐标再谈下钻。
        let (top, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        let inner = {
            let tw = top.lock().ok()?;
            if tw.has_drag_inner() {
                tw.drag_inner_hit(sx, sy)
                    .and_then(|(iid, ip, (dx, dy))| {
                        let claims = ip
                            .lock()
                            .ok()
                            .map(|iw| iw.drop_index_at(sx + dx, sy + dy).is_some())
                            .unwrap_or(false);
                        if claims {
                            Some((iid, ip, dx + ox, dy + oy))
                        } else {
                            None
                        }
                    })
            } else {
                None
            }
        };
        match inner {
            Some((iid, ip, dx, dy)) => {
                let use_inner = match &self.drag_source_owner {
                    Some((_, sp, _)) => !std::sync::Arc::ptr_eq(sp, &top) && std::sync::Arc::ptr_eq(sp, &ip),
                    None => true,
                };
                if use_inner {
                    Some((iid, ip, sx + dx - ox, sy + dy - oy))
                } else {
                    Some((top_id, top, sx, sy))
                }
            }
            None => Some((top_id, top, sx, sy)),
        }
    }

    /// M15·B1/B2 解析**同源预览的归属组件**：优先实际持有被拖项的组件（内层子件则不会被外层
    /// 容器误亮预览），无行级源时回退顶层源 id。返回 `(id, 指针, 坐标折算偏移)`。
    fn dnd_preview_owner(&self) -> Option<(u64, WidgetPtr, (f32, f32))> {
        let src = self.drag.source_id()?;
        if let Some((iid, sptr, off)) = &self.drag_source_owner {
            return Some((*iid, sptr.clone(), *off));
        }
        let (w, off) = self.dnd_widget(src)?;
        Some((src, w, off))
    }

    /// M15 A2 拖拽总线·按下：命中可拖拽源则进入待拖（不消费点击，组件自身按下逻辑照常）。
    /// A3：若源为行级组件（List/Tree/Table/Tab）或含行级的容器，携带行索引/文本与完整数据快照。
    pub fn drag_begin_at(&mut self, x: f32, y: f32) {
        if let Some(src) = self.hit_draggable(x, y) {
            // M15·B1/B2：记录实际拥有被拖项的组件与坐标折算量，供同源判定/自动接管/预览使用。
            self.drag_source_owner = self.resolve_drag_source_widget(src, x, y);
            match self.resolve_drag_item(src, x, y) {
                Some((idx, text, (_rx, _ry, rw, rh), any)) => {
                    self.drag_ghost = Some(DragGhost { w: rw, h: rh, label: text.clone(), cursor: (x, y) });
                    self.drag_source_any = any;
                    self.drag_source_index = Some(idx);
                    self.drag.on_press_with_item(x, y, src, Some(idx), Some(text));
                }
                None => {
                    // M15·B4：文本控件（TextArea/RichEditor）声明「只有命中选区才起拖」——按下未落在
                    // 选区上时不进入 Pending，否则整块文本区都会随拖动起拖、与原生扩展选区冲突。
                    let requires_item = self
                        .dnd_widget(src)
                        .and_then(|(w, _)| w.lock().ok().map(|ww| ww.dnd_requires_item_source()))
                        .unwrap_or(false);
                    if requires_item {
                        self.drag_source_owner = None;
                        return;
                    }
                    self.drag_ghost = None;
                    self.drag_source_any = None;
                    self.drag_source_index = None;
                    self.drag.on_press(x, y, src);
                }
            }
        } else {
            self.drag_source_owner = None;
        }
    }

    /// M15 A2 拖拽总线·移动：喂协调器，产出本步 DnD 事件。
    /// DragStart 路由到源；DragOver 命中落点时路由到落点并携插入行索引（供高亮/插入线），未命中则不发。
    /// 同时对命中落点驱动**边缘自动滚动**。未起拖时 phase=Idle→返回空（零回归）。
    pub fn drag_move_events(&mut self, x: f32, y: f32) -> Vec<Event> {
        if self.drag.phase() == crate::event::drag::DragPhase::Idle {
            return Vec::new();
        }
        // 幽灵跟随光标（Pending 阶段不绘制，无影响）。
        if let Some(g) = self.drag_ghost.as_mut() {
            g.cursor = (x, y);
        }
        let target = self.drop_target_for(x, y);
        self.drag_last_target = target;
        // 边缘自动滚动：光标悬停可滚动落点边缘时步进，标脏供重绘。
        if let Some(t) = target {
            if self.edge_scroll(t, x, y) {
                self.dirty_widgets.insert(t);
            }
            // 刷新插入指示线（行级落点才有；无行级插入位→不画线）。
            self.drag_insert_rect = self.resolve_drop_hint(t, x, y).map(|(_, r)| r);
        } else {
            self.drag_insert_rect = None;
        }
        // M15·B1 同源拖拽预览：实际持有被拖项的组件自行登记落点意图（如 Tab 分屏四缘高亮）。
        // 坐标按该组件自身空间折算（顶层为原值）；内层子件预览不会被外层容器抢去。
        if let Some((oid, optr, (dx, dy))) = self.dnd_preview_owner() {
            let changed = optr
                .lock()
                .ok()
                .map(|mut ww| ww.dnd_set_preview(x + dx, y + dy))
                .unwrap_or(false);
            if changed {
                self.dirty_widgets.insert(oid);
                self.needs_full_render = true;
            }
        }
        match self.drag.on_move(x, y) {
            Some(mut e) => {
                if e.event_type == EventType::DragOver {
                    match target {
                        Some(t) => {
                            e.widget_id = t;
                            if let Some(idx) = self.resolve_drop_index(t, x, y) {
                                e = e.with_item_index(idx);
                            }
                            vec![e]
                        }
                        None => Vec::new(),
                    }
                } else {
                    vec![e]
                }
            }
            None => Vec::new(),
        }
    }

    /// M15·B1/B2 解析**同源自动接管的处理组件**：候选顶层 id 依次为「注册落点」与「坐标命中的任意
    /// 顶层组件」，逐个下钻取实际处理放置的组件，保留**与拖拽源同一组件**者。
    /// 后者使应用零 DSL 声明也能得到行重排（List 包在 ScrollView/Tab 页面里时，内层子件不在
    /// registry 顶层 map，常规最小面积命中找不到它）。
    /// 返回 `(顶层 id, 处理组件 id, 处理组件指针, 自身空间 x, 自身空间 y)`。
    fn resolve_takeover_handler(&self, x: f32, y: f32) -> Option<(u64, u64, WidgetPtr, f32, f32)> {
        let mut cands: Vec<u64> = Vec::new();
        if let Some(t) = self.drop_target_for(x, y) {
            cands.push(t);
        }
        if let Some(t) = self.hit_any_widget(x, y) {
            if !cands.contains(&t) {
                cands.push(t);
            }
        }
        let src = self.drag.source_id();
        for t in cands {
            if let Some((hid, handler, hx, hy)) = self.resolve_dnd_handler(t, x, y) {
                let same_source = match &self.drag_source_owner {
                    Some((_, sp, _)) => std::sync::Arc::ptr_eq(sp, &handler),
                    None => hid == t && src == Some(t),
                };
                if same_source {
                    return Some((t, hid, handler, hx, hy));
                }
            }
        }
        None
    }

    /// M15·B1/B2 清除同源预览高亮（如 Tab 分屏四缘）：投给实际持有被拖项的组件。
    /// `owner` 为`on_release` 前抓下的快照（协调器释放后会清空源 id）。
    fn clear_dnd_preview(&mut self, owner: &Option<(u64, WidgetPtr, (f32, f32))>) {
        if let Some((oid, optr, _)) = owner {
            if let Ok(mut ww) = optr.lock() {
                if ww.dnd_clear_preview() {
                    self.dirty_widgets.insert(*oid);
                    self.needs_full_render = true;
                }
            }
        }
    }

    /// M15 A2 拖拽总线·释放：命中落点产出 Drop（路由到落点，携插入索引与源行完整数据），
    /// 否则 DragEnd（路由到源）；未起拖为空。同时清理幽灵与数据快照。
    ///
    /// M15·B1/B2 框架自动接管：落点上**实际处理放置的组件**与拖拽源同一组件时先问该组件自身
    /// （[`Widget::dnd_auto_drop`]）——Tab 自动重排/分屏、List/Tree/Table 自动行重排，
    /// 重排结果另存于 [`WidgetRegistry::take_dnd_reorder`] 供 app 层回写 View 模型；
    /// `@drop` 回调仍照旧派发（携 `source_index`=from、`item_index`=插入位）。
    pub fn drag_release_events(&mut self, x: f32, y: f32) -> Vec<Event> {
        if self.drag.phase() == crate::event::drag::DragPhase::Idle {
            self.drag_ghost = None;
            self.drag_source_any = None;
            self.drag_insert_rect = None;
            self.drag_source_index = None;
            self.drag_source_owner = None;
            self.dnd_layer_pending = None;
            return Vec::new();
        }
        // 预览归属需在协调器释放（会清空源 id）前拓下。
        let preview_owner = self.dnd_preview_owner();
        // M15·C3 常驻层把手：只有「确实起拖了」（越过阈值）才排出改锚/改厚度请求——未越阈值的
        // 按下是普通点击（rail 按钮照常走 @click）。请求只携释放点，不在此改全局表：窗口逻辑
        // 尺寸的权威源在视图侧，且改锚后需走与 resize 同源的整树重排（涉及 VIEW_REGISTRY/await），
        // 故只排队、落地归 app（见 take_dnd_layer）。
        self.dnd_layer_pending = if self.drag.is_active() {
            self.drag
                .source_id()
                .and_then(|s| self.layer_handles.get(&s).cloned())
                .map(|(ui_name, mode)| crate::ui::persistent_layer::LayerDragRequest { ui_name, mode, x, y })
        } else {
            None
        };
        let target = self.drop_target_for(x, y).or(self.drag_last_target);
        let src_index = self.drag.item_index().or(self.drag_source_index);
        // M15·B1/B2 同源接管落点（已保证与拖拽源同组件）：无注册落点时也算作有效释放，
        // 使零 DSL 的行重排/分屏照旧生效。
        let takeover = self.resolve_takeover_handler(x, y);
        let ev = self.drag.on_release(x, y, target.is_some() || takeover.is_some());
        self.drag_last_target = None;
        self.drag_ghost = None;
        self.drag_insert_rect = None;
        self.drag_source_index = None;
        let any = self.drag_source_any.take();
        // M15·B4 拖起若为文字选区（载荷是 String），暂存供跨控件复制判定（`any` 稍后会被 move 进事件）。
        let dropped_text = any.as_ref().and_then(|a| a.downcast_ref::<String>()).cloned();
        let takeover_handled = takeover.is_some();
        // 收尾无论结果如何均清除同源预览（如 Tab 分屏高亮）。
        self.clear_dnd_preview(&preview_owner);
        match ev {
            Some(mut e) => {
                // M15·B4 残余：文字拖拽落地后的文本快照 `(widget id, 全文)`，在 Drop 之后补发 `@input`。
                let mut text_inputs: Vec<(u64, String)> = Vec::new();
                if e.event_type == EventType::Drop {
                    if let Some(t) = target {
                        e.widget_id = t;
                        if let Some(idx) = self.resolve_drop_index(t, x, y) {
                            e = e.with_item_index(idx);
                        }
                    }
                    // M15·B1/B2 框架自动接管（`resolve_takeover_handler` 已保证与拖拽源同组件，
                    // 跨组件拖放仍全权交应用侧回调）：问处理组件自身要否自动重排/改结构。
                    if let Some((tid, hid, handler, hx, hy)) = takeover {
                        if target.is_none() {
                            // 无声明落点：事件仍挂顶层容器 id（应用未声明 @drop 则自然忽略）。
                            e.widget_id = tid;
                        }
                        let outcome = match handler.lock() {
                            Ok(mut hw) => {
                                let o = hw.dnd_auto_drop(src_index, hx, hy);
                                // 同源移动改的是控件内部文本（Restructured）：取快照以补发 @input。
                                if matches!(o, DndAuto::Restructured) {
                                    if let Some(snapshot) = hw.dnd_text_snapshot() {
                                        text_inputs.push((hid, snapshot));
                                    }
                                }
                                o
                            }
                            Err(_) => DndAuto::Ignored,
                        };
                        if !matches!(outcome, DndAuto::Ignored) {
                            self.dirty_widgets.insert(hid);
                            self.needs_full_render = true;
                            if let DndAuto::Reordered { from, to } = outcome {
                                self.dnd_reorder_pending = Some((hid, from, to));
                            }
                            if e.source_index.is_none() {
                                if let Some(i) = src_index {
                                    e = e.with_source_index(i);
                                }
                            }
                        }
                    }
                    // M15·B4 跨控件文字复制：源≠落点（未被同源接管消化）、落点声明接受文本、
                    // 且拖起载荷为文本时，由框架在落点光标处就地插入（无需应用侧写 @drop 回写）。
                    if !takeover_handled {
                        if let (Some(t), Some(txt)) = (target, dropped_text.as_deref()) {
                            // M15·C0：落点与源同样可指容器内层子件（如拖进 ScrollView 内容里的 TextArea）。
                            if let Some((w, (ox, oy))) = self.dnd_widget(t) {
                                if let Ok(mut ww) = w.lock() {
                                    if ww.dnd_accepts_text() && ww.dnd_insert_text(&txt, x + ox, y + oy) {
                                        self.dirty_widgets.insert(t);
                                        self.needs_full_render = true;
                                        if let Some(snapshot) = ww.dnd_text_snapshot() {
                                            text_inputs.push((t, snapshot));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(a) = any {
                        e = e.with_item_any(a);
                    }
                }
                self.drag_source_owner = None;
                // 文字拖拽与逐键输入同一条回写链路：Drop 之后按序补发 `@input`（未声明该回调的应用自然忽略）。
                let mut out = vec![e];
                out.extend(text_inputs.into_iter().map(|(id, text)| Event::new(EventType::Input, id).with_value(text)));
                out
            }
            None => {
                self.drag_source_owner = None;
                Vec::new()
            }
        }
    }

    /// M15·B1/B2 取走并清空「框架已自动完成的同源重排」`(组件 id, from, to)`。
    /// app 层在本次拖拽事件派发后调用，据此把新顺序回写 View 的绑定模型。
    pub fn take_dnd_reorder(&mut self) -> Option<(u64, usize, usize)> {
        self.dnd_reorder_pending.take()
    }

    /// M15 A2 拖拽总线·取消（Escape / 移出窗口）：进行中转 DragEnd 收尾（路由到源），否则空。
    pub fn drag_cancel_events(&mut self) -> Vec<Event> {
        let preview_owner = self.dnd_preview_owner();
        self.drag_last_target = None;
        self.drag_ghost = None;
        self.drag_insert_rect = None;
        self.drag_source_any = None;
        self.drag_source_index = None;
        // M15·C3 取消（Escape / 移出窗口）不改停靠位也不改厚度。
        self.dnd_layer_pending = None;
        // M15·B1 取消同样清除同源预览高亮（不重排、不改结构）。
        self.clear_dnd_preview(&preview_owner);
        self.drag_source_owner = None;
        self.drag.on_cancel().map(|e| vec![e]).unwrap_or_default()
    }

    /// M15·B3 OS 文件拖放：把文件绝对路径列表投递到当前光标位置命中的放置落点（`drop-target`），
    /// 派发 `@drop`（`item_data` 为换行拼接的路径文本，`item_data_any` 为 `Vec<String>` 供 downcast）。
    /// 未命中落点则忽略（外部拖放无应用内源，不产 DragEnd）。
    pub fn handle_file_drop(&mut self, x: f32, y: f32, files: Vec<String>) -> Vec<Event> {
        let Some(target) = self.hit_drop_target(x, y) else { return Vec::new(); };
        let joined = files.join("\n");
        let e = Event::new(EventType::Drop, target)
            .with_value(format!("{:.1},{:.1}", x, y))
            .with_item_data(joined)
            .with_item_any(Box::new(files));
        self.dirty_widgets.insert(target);
        vec![e]
    }

    /// 当前拖拽源组件 id（供 Overlay 层绘制幽灵影像）。
    pub fn drag_source(&self) -> Option<u64> {
        self.drag.source_id()
    }

    /// 当前命中落点组件 id（供落点高亮/插入指示线）。
    pub fn drag_target(&self) -> Option<u64> {
        self.drag_last_target
    }

    /// M34·H2 抬起派发门面：按**上一次按下**登记的宿主回到同一作用域。
    /// 不能靠抬起坐标重新判定：在抽屉里按下 Slider 后拖出面板再松手，抬起点已不在子件矩形内。
    pub fn handle_mouse_release(&mut self, x: f32, y: f32, render: &mut dyn Render) -> Vec<Event> {
        let host = self.last_press_host.take();
        let scoped = match host {
            Some(h) => self.begin_host_scope(h),
            None => false,
        };
        let events = self.handle_mouse_release_inner(x, y, render);
        if scoped {
            self.end_host_scope();
        }
        events
    }

    fn handle_mouse_release_inner(&mut self, x: f32, y: f32, _render: &mut dyn Render) -> Vec<Event> {
        let mut events = Vec::new();
        // M15 A2 拖拽总线：释放收尾——若内部 DnD 进行中产出 Drop（落点）+ DragEnd（源）。
        events.extend(self.drag_release_events(x, y));
        // SpeedDial 释放收尾需在循环外重注册 Overlay（循环持有 self.widgets 借用，
        // 不能中途调用 &mut self 的 register_overlay），故先收集待注册条目。
        let mut sd_reregister: Vec<OverlayEntry> = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                // Canvas 鼠标交互：抬起时若当前拖拽目标为该画布 → 派发 @mouseup（画布局部坐标）
                // 并清除拖拽目标，结束一次「按下-拖拽-抬起」序列。
                if let Some(canvas) = w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>() {
                    if self.dragging_widget_id == Some(*id) {
                        let lx = x - canvas.x;
                        let ly = y - canvas.y;
                        events.push(Event::new(EventType::MouseUp, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        self.dragging_widget_id = None;
                    }
                }
                // MouseArea：抬起若为该区域拖拽目标 → 派发 @mouseup（局部坐标），
                // 并按 QML onClicked 语义在「抬起点仍在区域内」时补发 @click。复位按下态、清除目标。
                if let Some(area) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>() {
                    if self.dragging_widget_id == Some(*id) {
                        let lx = x - area.x;
                        let ly = y - area.y;
                        let inside = area.is_inside(x, y);
                        area.is_pressed = false;
                        events.push(Event::new(EventType::MouseUp, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        if inside {
                            events.push(Event::new(EventType::Click, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        }
                        self.dragging_widget_id = None;
                    }
                }
                // M10·SwipeLayout 抬起：若为该容器拖拽目标→驱动松手吸附/回弹，清除拖拽目标。
                if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>() {
                    if self.dragging_widget_id == Some(*id) {
                        if swipe.handle_mouse_release(x, y) {
                            self.dirty_widgets.insert(*id);
                        }
                        self.dragging_widget_id = None;
                    }
                }
                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if button.is_pressed {
                        button.is_pressed = false;
                        self.dirty_widgets.insert(*id);
                    }
                }
                // M22·B4① 通用抬起出口：自定义组件在此复位 `:pressed` 按下态
                //（内置组件未覆写 on_mouse_release，默认 false 即零开销跳过）。
                if w.is_interactive() && w.on_mouse_release(x, y) {
                    self.dirty_widgets.insert(*id);
                }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    if slider.is_dragging {
                        use crate::operation::clickable::Clickable;
                        slider.handle_mouse_release();
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.is_dragging {
                        use crate::operation::clickable::Clickable;
                        splitter.handle_mouse_release();
                        self.dirty_widgets.insert(*id);
                        // S3：抬起派发 @change（定值）——拖拽结束后的最终比例。
                        events.push(Event::new(EventType::Change, *id).with_value(splitter.split_ratio));
                    }
                    // S1：子件抬起复位（Button 按下态 / Input·TextArea 选区拖拽 / Slider 拖拽 /
                    // Tab 页内 Code 拖选与滚动条拖拽）+ 冒泡回收
                    if splitter.has_children() {
                        splitter.handle_content_mouse_release(x, y);
                        events.extend(splitter.take_pending_events());
                        self.dirty_widgets.insert(*id);
                    }
                }

                // D2：Scene3D 轨道拖拽结束——复位拖拽态并清除拖拽目标
                //（残留目标会阻挡 Canvas/MouseArea/Scene3D 的后续按下判定）
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if s3d.orbit_dragging {
                        s3d.end_orbit_drag();
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }

                // D3：orbit 关闭态拾取抬起——按下与抬起均落在视口内则射线拾取，
                // 命中实体名（未命名回退下标字符串）作为 value 派发 @click（QML onClicked 语义）。
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if let Some((px, py)) = s3d.pick_press.take() {
                        let inside = s3d.width > 0.0
                            && s3d.height > 0.0
                            && x >= s3d.x
                            && x <= s3d.x + s3d.width
                            && y >= s3d.y
                            && y <= s3d.y + s3d.height;
                        if inside {
                            if let Some(name) = s3d.pick_entity_name(px, py) {
                                events.push(Event::new(EventType::Click, *id).with_value(name));
                            }
                        }
                    }
                }

                if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                    if cp.is_dragging() {
                        // ColorPicker：面板滑条拖拽结束，有变化则派发 @change（hex）
                        if let Some(hex) = cp.end_drag() {
                            events.push(Event::new(EventType::Change, *id).with_value(hex));
                        }
                        self.dirty_widgets.insert(*id);
                        self.overlay_dirty = true;
                    }
                }

                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_dragging {
                        if let Some(selected_text) = input.end_drag_selection() {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Select, *id).with_value(selected_text));
                        }
                    }
                }

                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_resizing {
                        textarea.end_resize();
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if textarea.is_scrollbar_dragging {
                        textarea.is_scrollbar_dragging = false;
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if textarea.is_dragging {
                        if let Some(selected_text) = textarea.end_drag_selection() {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Select, *id).with_value(selected_text));
                        } else {
                            self.dirty_widgets.insert(*id);
                        }
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }

                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_scrollbar_dragging {
                        rich.is_scrollbar_dragging = false;
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if rich.is_dragging {
                        if let Some(selected_text) = rich.end_drag_selection() {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Select, *id).with_value(selected_text));
                        } else {
                            self.dirty_widgets.insert(*id);
                        }
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }

                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    if list.is_scrolling() {
                        list.handle_mouse_released();
                        self.dirty_widgets.insert(*id);
                    }
                }
                // Code：结束滚动条拖拽 / 结束原生拖动扩展选区（非空选区派发 @select，M15·B4 残余）
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    if code.end_scrollbar_drag() {
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if code.is_dragging {
                        if let Some(selected_text) = code.end_drag_selection() {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Select, *id).with_value(selected_text));
                        } else {
                            self.dirty_widgets.insert(*id);
                        }
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    if tree.is_scrolling() {
                        tree.handle_mouse_released();
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 仅在真在拖拽时复位并标脏；同时清除拖拽目标，否则残留目标会阻挡
                    // Canvas/MouseArea 的按下判定（它们只在 dragging_widget_id 为空时才抢按下）
                    if table.is_scrollbar_dragging() {
                        table.handle_mouse_released();
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    dialog.handle_mouse_release();
                }
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    drawer.handle_mouse_release();
                }
                // FloatLayout：结束拖拽/缩放并吸边；吸边/尺寸变化 → 登记 Overlay 重注册（下一帧 process_overlay_reregister 全量重画）
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    if fl.is_dragging || fl.is_resizing {
                        fl.handle_mouse_release(self.window_width, self.window_height);
                        self.pending_overlay_reregister.insert(*id);
                        self.overlay_dirty = true;
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }
                // SpeedDial：浮层 FAB 释放收尾。
                // - 拖拽中：结束拖拽并把 FAB 夹回窗口范围，重注册 Overlay 反映新坐标。
                // - 仅待判定（纯点击，未越过阈值）：据按下瞬间的开/合态切换菜单，重注册 Overlay 并派发子项 @click。
                if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    if sd.is_dragging {
                        sd.end_drag(self.window_width, self.window_height);
                        sd_reregister.push(sd.create_overlay_entry(*id));
                        self.dirty_widgets.insert(*id);
                        self.overlay_dirty = true;
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    } else if sd.drag_pending {
                        match sd.release_toggle(*id) {
                            crate::component::widget::speed_dial::SpeedDialPressAction::Expand(entry) => {
                                sd_reregister.push(entry);
                            }
                            crate::component::widget::speed_dial::SpeedDialPressAction::CollapseWith(handler) => {
                                sd_reregister.push(sd.create_overlay_entry(*id));
                                self.needs_full_render = true;
                                if let Some(h) = handler {
                                    events.push(Event::new(EventType::Click, *id).with_value(h));
                                }
                            }
                            _ => {}
                        }
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }
                // TabControl: 转发 release 到内容组件（Splitter/Slider 等）；同时复位溢出滚动条滑块/分屏分隔条拖拽
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    let was_split_drag = tab.is_split_bar_dragging();
                    // M15·C2：抬起前记录页内 Code 是否拖选中（handle_mouse_release 内部会复位，
                    // 拖过则必须清除拖拽目标，否则残留阻挡 Canvas/MouseArea 的按下判定）
                    let was_code_drag = tab.is_inner_code_dragging();
                    if tab.end_strip_drag() {
                        self.dirty_widgets.insert(*id);
                        if was_split_drag {
                            self.needs_full_render = true;
                        }
                        // 按下时登记过拖拽目标，抬起必须清除，否则残留会阻挡 Canvas/MouseArea 的按下判定
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if tab.handle_mouse_release(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                    // M15·C2：页内 Code 拖选结束——同样清除以 Tab 为目标的拖拽登记
                    if was_code_drag && self.dragging_widget_id == Some(*id) {
                        self.dragging_widget_id = None;
                    }
                    // M16：回收页内 Splitter 抬起定值冒泡的 @change（与 ScrollView 同款上抛）；
                    // M15·C2 同时回收页内 Code 抬起冒泡的 @select（源 id = 子件 template_id）
                    events.extend(tab.take_pending_events());
                }
                // ScrollView: 结束滑块拖拽 + 转发 release 到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.viewport_width = self.window_width;
                    if scroll.handle_mouse_release(x, y) {
                        self.dirty_widgets.insert(*id);
                        // 内部组件（Table 等）或自身滑块刚结束拖拽：同样的拖拽目标必须清除
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    // 回收内部 Canvas 抬起冒泡的 @mouseup
                    events.extend(scroll.take_pending_events());
                }
                // Badge: 复位内部子组件（Button）的按下态
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                    if badge.handle_content_mouse_release() {
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
        // ScrollView 内部 ColorPicker：不在顶层 widgets，经内部源映射单独结束拖拽
        // M34·H2 内层源出口借用了 `&self`（作用域内恒空），故循环只收集变更、出循环再统一写回
        let cp_drag_ends: Vec<(u64, Option<String>)> = {
            let mut out = Vec::new();
            for (id, widget) in self.inner_overlay_sources() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        if cp.is_dragging() {
                            out.push((*id, cp.end_drag()));
                        }
                    }
                }
            }
            out
        };
        for (id, hex) in cp_drag_ends {
            if let Some(hex) = hex {
                events.push(Event::new(EventType::Change, id).with_value(hex));
            }
            self.dirty_widgets.insert(id);
            self.overlay_dirty = true;
        }
        // SpeedDial：循环收集的 Overlay 重注册，在借用释放后统一应用。
        for entry in sd_reregister {
            self.register_overlay(entry);
        }
        events
    }

    /// M34·H2 拖拽派发门面：同抬起，沿用上一次按下登记的宿主作用域（不消费，拖拽会多次进入）。
    /// 作用域内子件已在主表 ⇒ 通用拖拽快路径（按 `dragging_widget_id` 直达）天然能命中它们。
    pub fn handle_mouse_drag(&mut self, x: f32, y: f32, render: &mut dyn Render) -> (bool, Vec<Event>) {
        let scoped = match self.last_press_host {
            Some(h) => self.begin_host_scope(h),
            None => false,
        };
        let result = self.handle_mouse_drag_inner(x, y, render);
        if scoped {
            self.end_host_scope();
        }
        result
    }

    fn handle_mouse_drag_inner(&mut self, x: f32, y: f32, render: &mut dyn Render) -> (bool, Vec<Event>) {
        // ColorPicker 拖拽续传：滑条按下后保持拖拽态，移动直接喂给组件
        //（内部 ColorPicker 不在顶层 widgets，快速/慢速路径均覆盖不到）
        if let Some((cp_id, widget)) = self.find_open_color_picker() {
            let dragging = widget.lock().ok()
                .and_then(|w| w.as_any().downcast_ref::<crate::component::widget::color_picker::ColorPicker>().map(|cp| cp.is_dragging()))
                .unwrap_or(false);
            if dragging {
                if let Ok(mut w) = widget.lock() {
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        let (base_changed, panel_changed) = cp.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(cp_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                }
                return (true, Vec::new());
            }
        }
        /// Overlay 操作（延迟执行，避免借用冲突）
        enum OverlayAction {
            Register(OverlayEntry),
            #[allow(dead_code)]
            Unregister(u64),
        }
        let mut any_dragging = false;
        let mut events: Vec<Event> = Vec::new();
        let mut overlay_actions: Vec<OverlayAction> = Vec::new();
        // ScrollView 内部因拖桢滚动收起的 Select：需同步从 overlay_inner_sources 中同步移除
        let mut scroll_inner_unregs: Vec<u64> = Vec::new();

        // M15 A2 拖拽总线：内部 DnD 识别（独立于组件自理拖拽）。未起拖时状态机 Idle→返回空，零回归。
        {
            let dnd = self.drag_move_events(x, y);
            if !dnd.is_empty() {
                events.extend(dnd);
            }
        }

        // 快速路径：如果有缓存的拖拽 widget ID，直接定位
        if let Some(drag_id) = self.dragging_widget_id {
            if let Some(widget) = self.widgets.get(&drag_id) {
                if let Ok(mut w) = widget.lock() {
                    // D2：Scene3D 轨道拖拽旋转（拖拽态必须保持；姿态有增量变化才标脏重绘）
                    #[cfg(feature = "3d")]
                    if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                        if s3d.orbit_dragging {
                            any_dragging = true;
                            if s3d.orbit_drag(x, y) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // M10·SwipeLayout 拖拽：处于 Dragging 态时跟手更新偏移，需要重绘则标脏；
                    // 保持 any_dragging=true 拖拽态直至抬起清除目标。
                    if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>() {
                        if matches!(swipe.state, crate::component::widget::swipe_layout::SwipeState::Dragging { .. }) {
                            any_dragging = true;
                            if swipe.handle_mouse_drag(x, y) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // Slider
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        if slider.is_dragging {
                            any_dragging = true;
                            use crate::operation::hoverable::Hoverable;
                            let old_key = slider.drag_key();
                            slider.handle_mouse_move(x, y);
                            // 拖动实时派发 @input（Element 语义；区间模式任一柄变化即派发并携带双值）
                            if slider.drag_key() != old_key {
                                events.push(Event::new(EventType::Input, drag_id).with_value(slider.event_value()));
                            }
                            self.dirty_widgets.insert(drag_id);
                        }
                    }
                    // Input
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_dragging && !input.is_disabled {
                            any_dragging = true;
                            if input.update_drag_selection(x, render) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // TextArea: 滚动条拖拽 / 拖拽选区
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_resizing {
                            any_dragging = true;
                            textarea.update_resize(x, y);
                            self.dirty_widgets.insert(drag_id);
                            self.needs_full_render = true;
                        } else if textarea.is_scrollbar_dragging {
                            any_dragging = true;
                            textarea.scroll_from_drag(y, render);
                            self.dirty_widgets.insert(drag_id);
                        } else if textarea.is_dragging {
                            any_dragging = true;
                            if textarea.update_drag_selection(x, y, render) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // RichEditor: 滚动条拖拽 / 拖拽选区
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_scrollbar_dragging {
                            any_dragging = true;
                            rich.scroll_from_drag(y, render);
                            self.dirty_widgets.insert(drag_id);
                        } else if rich.is_dragging {
                            any_dragging = true;
                            if rich.update_drag_selection(x, y, render) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // List
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        if list.is_scrolling() {
                            any_dragging = true;
                            list.handle_mouse_drag(y);
                            self.dirty_widgets.insert(drag_id);
                        }
                    }
                    // Code: 滚动条拖拽 / 拖拽选区（滚动条与 TextArea/RichEditor 同法；
                    // 选区 M15·B4 残余）
                    if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                        if code.is_scrollbar_dragging {
                            any_dragging = true;
                            code.scroll_from_drag(y);
                            self.dirty_widgets.insert(drag_id);
                        } else if code.is_dragging && !code.readonly {
                            any_dragging = true;
                            if code.update_drag_selection(x, y, render) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // Tree
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        if tree.is_scrolling() {
                            any_dragging = true;
                            tree.handle_mouse_drag(y);
                            self.dirty_widgets.insert(drag_id);
                        }
                    }
                    // Table：自身滚动条拖拽（按下时已登记 dragging_widget_id）
                    if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                        if table.is_scrollbar_dragging() {
                            any_dragging = true;
                            if table.handle_mouse_drag(x, y) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // Tab：标签条溢出滚动条滑块 / 分屏分隔条拖拽 / 页内 Code 拖选跟手（按下时均已登记 dragging_widget_id）
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        if tab.is_strip_dragging() {
                            any_dragging = true;
                            // M15·B1：标签条滚动仅自身重绘即可；分隔条拖拽改变两栏矩形与内层子件布局，
                            // 需整屏重绘以清掉上一帧残像（与标签页切换同处理）。
                            let split_drag = tab.is_split_bar_dragging();
                            if tab.handle_strip_drag(x, y) {
                                self.dirty_widgets.insert(drag_id);
                                if split_drag {
                                    self.needs_full_render = true;
                                }
                            }
                        } else if tab.is_inner_code_dragging() {
                            // M15·C2：页内 Code 拖动扩展选区跟手（无 render，缓存几何反算；
                            // 页内件靠 Tab 整块重绘刷新，标脏容器即可）
                            any_dragging = true;
                            if tab.handle_content_mouse_move(x, y) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // Dialog
                    if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                        if dialog.is_dragging {
                            any_dragging = true;
                            dialog.handle_mouse_move(x, y);
                            let overlay = dialog.create_overlay_entry(drag_id, self.window_width, self.window_height);
                            overlay_actions.push(OverlayAction::Register(overlay));
                        }
                    }
                    // FloatLayout（非模态悬浮窗：拖拽移动 / 右下角缩放跟手，经 Overlay 重注册刷新）
                    if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                        if fl.is_dragging || fl.is_resizing {
                            any_dragging = true;
                            fl.handle_mouse_move(x, y);
                            let overlay = fl.create_overlay_entry(drag_id, self.window_width, self.window_height);
                            overlay_actions.push(OverlayAction::Register(overlay));
                        }
                    }
                    // SpeedDial：浮层 FAB 拖拽。按下触发器登记待判定态后，移动经 handle_drag 判定：
                    // 越过阈值转拖拽平移本体，位移变化即重注册 Overlay（以新坐标刷新）。
                    if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                        if sd.is_gesturing() {
                            any_dragging = true;
                            let so = sd.scroll_offset;
                            if sd.handle_drag(x, y + so) {
                                let overlay = sd.create_overlay_entry(drag_id);
                                overlay_actions.push(OverlayAction::Register(overlay));
                            }
                        }
                    }
                    // Splitter
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        if splitter.is_dragging {
                            any_dragging = true;
                            use crate::operation::hoverable::Hoverable;
                            let old_ratio = splitter.split_ratio;
                            splitter.handle_mouse_move(x, y);
                            // S3：拖动实时派发 @input（比例变化才发）
                            if (splitter.split_ratio - old_ratio).abs() > 1e-4 {
                                events.push(Event::new(EventType::Input, drag_id).with_value(splitter.split_ratio));
                            }
                            self.dirty_widgets.insert(drag_id);
                        } else if splitter.has_children() {
                            // S1：未拖分隔条时，子件拖拽（Slider 滑柄 / Input·TextArea 选区）转发下钻
                            if splitter.handle_content_drag(x, y, render) {
                                any_dragging = true;
                                self.dirty_widgets.insert(drag_id);
                                events.extend(splitter.take_pending_events());
                            }
                        }
                    }
                    // ScrollView: 滑块拖拽
                    if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                        if scroll.is_thumb_dragging {
                            any_dragging = true;
                            scroll.handle_thumb_drag(y);
                            self.dirty_widgets.insert(drag_id);
                            // 采捕内部 Select 因滚动强制收起后冒泡的 Unregister 请求
                            for req in scroll.take_pending_overlay() {
                                if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                    scroll_inner_unregs.push(sid);
                                }
                            }
                            // 拖拽滚动偏移变化冒泡的 @scroll 合入事件队列
                            events.extend(scroll.take_pending_events());
                            // M7 #14：ScrollView 内嵌 Html 跟随拖拽滚动平移
                            Self::update_html_overlay_for_scroll(&*scroll);
                            Self::update_video_overlay_for_scroll(&*scroll);
                        } else if scroll.is_thumb_dragging_x {
                            any_dragging = true;
                            scroll.handle_thumb_drag_x(x);
                            self.dirty_widgets.insert(drag_id);
                            // 采捕内部 Select 因横向滚动强制收起后冒泡的 Unregister 请求
                            for req in scroll.take_pending_overlay() {
                                if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                    scroll_inner_unregs.push(sid);
                                }
                            }
                            events.extend(scroll.take_pending_events());
                            // M7 #14：横向滚动后更新 Html 叠加层
                            Self::update_html_overlay_for_scroll(&*scroll);
                            Self::update_video_overlay_for_scroll(&*scroll);
                        } else {
                            // 内部 Slider/Splitter 拖拽（内部组件由 ScrollView 持有，不在顶层 widgets 中）
                            let (inner_dragging, inputs) = scroll.handle_content_drag(x, y, render);
                            if inner_dragging {
                                any_dragging = true;
                                self.dirty_widgets.insert(drag_id);
                                for (tid, val) in inputs {
                                    events.push(Event::new(EventType::Input, tid).with_value(val));
                                }
                            }
                            // 回收内部 Canvas 拖拽冒泡的 @mousedrag
                            events.extend(scroll.take_pending_events());
                        }
                    }
                    // Canvas 鼠标交互：拖拽目标已登记为画布 → 派发 @mousedrag（画布局部坐标），
                    // 置 any_dragging=true 保持拖拽态，直至抬起清除目标。
                    if let Some(canvas) = w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>() {
                        // 拖拽态必须保持（即使本采样点被节流丢弃），直到抬起清除目标。
                        any_dragging = true;
                        let throttle = canvas.event_throttle_ms;
                        let lx = x - canvas.x;
                        let ly = y - canvas.y;
                        // 前缘节流：throttle=0 立即派发；否则距上次派发不足间隔的采样点丢弃（首个立即派发）。
                        let dispatch = if throttle == 0 {
                            true
                        } else {
                            let now = crate::common::time_compat::Instant::now();
                            match self.canvas_event_last_at.get(&drag_id) {
                                Some(prev) => now.duration_since(*prev).as_millis() as u64 >= throttle,
                                None => true,
                            }
                        };
                        if dispatch {
                            self.canvas_event_last_at.insert(drag_id, crate::common::time_compat::Instant::now());
                            events.push(Event::new(EventType::MouseDrag, drag_id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        }
                    }
                    // MouseArea 拖拽：拖拽目标为区域 → 派发 @mousedrag（区域局部坐标），
                    // 前缘节流（复用 canvas_event_last_at 时间戳表，按 id 区分），拖拽态恒保持至抬起。
                    if let Some(area) = w.as_any().downcast_ref::<crate::component::widget::mouse_area::MouseArea>() {
                        any_dragging = true;
                        let throttle = area.event_throttle_ms;
                        let lx = x - area.x;
                        let ly = y - area.y;
                        let dispatch = if throttle == 0 {
                            true
                        } else {
                            let now = crate::common::time_compat::Instant::now();
                            match self.canvas_event_last_at.get(&drag_id) {
                                Some(prev) => now.duration_since(*prev).as_millis() as u64 >= throttle,
                                None => true,
                            }
                        };
                        if dispatch {
                            self.canvas_event_last_at.insert(drag_id, crate::common::time_compat::Instant::now());
                            events.push(Event::new(EventType::MouseDrag, drag_id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        }
                    }
                }
            }
            // 如果拖拽已结束，清除缓存
            if !any_dragging {
                self.dragging_widget_id = None;
            }
            // 延迟执行 Overlay 操作
            for action in overlay_actions {
                match action {
                    OverlayAction::Register(entry) => self.register_overlay(entry),
                    OverlayAction::Unregister(id) => self.unregister_overlay(id),
                }
            }
            for sid in scroll_inner_unregs {
                self.overlay_inner_sources.remove(&sid);
                self.unregister_overlay(sid);
            }
            return (any_dragging, events);
        }

        // 慢速路径：没有缓存，遍历所有 widget 查找拖拽中的组件
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    if slider.is_dragging {
                        any_dragging = true;
                        use crate::operation::hoverable::Hoverable;
                        let old_key = slider.drag_key();
                        slider.handle_mouse_move(x, y);
                        // 拖动实时派发 @input（Element 语义；区间模式任一柄变化即派发并携带双值）
                        if slider.drag_key() != old_key {
                            events.push(Event::new(EventType::Input, *id).with_value(slider.event_value()));
                        }
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    }
                }

                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_dragging {
                        any_dragging = true;
                        if input.update_drag_selection(x, render) {
                            self.dirty_widgets.insert(*id);
                        }
                        self.dragging_widget_id = Some(*id);
                    }
                }

                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_resizing {
                        any_dragging = true;
                        textarea.update_resize(x, y);
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                        self.dragging_widget_id = Some(*id);
                    } else if textarea.is_scrollbar_dragging {
                        any_dragging = true;
                        textarea.scroll_from_drag(y, render);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    } else if textarea.is_dragging {
                        any_dragging = true;
                        if textarea.update_drag_selection(x, y, render) {
                            self.dirty_widgets.insert(*id);
                        }
                        self.dragging_widget_id = Some(*id);
                    }
                }

                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_scrollbar_dragging {
                        any_dragging = true;
                        rich.scroll_from_drag(y, render);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    } else if rich.is_dragging {
                        any_dragging = true;
                        if rich.update_drag_selection(x, y, render) {
                            self.dirty_widgets.insert(*id);
                        }
                        self.dragging_widget_id = Some(*id);
                    }
                }

                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    if list.is_scrolling() {
                        any_dragging = true;
                        list.handle_mouse_drag(y);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    if tree.is_scrolling() {
                        any_dragging = true;
                        tree.handle_mouse_drag(y);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    }
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_scrollbar_dragging() {
                        any_dragging = true;
                        if table.handle_mouse_drag(x, y) {
                            self.dirty_widgets.insert(*id);
                        }
                        // 首次移动若未在按下时登记目标（如按下后窗口重建），补登记以保持拖拽连贯
                        self.dragging_widget_id = Some(*id);
                    }
                }
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    if dialog.is_dragging {
                        any_dragging = true;
                        dialog.handle_mouse_move(x, y);
                        let overlay = dialog.create_overlay_entry(*id, self.window_width, self.window_height);
                        overlay_actions.push(OverlayAction::Register(overlay));
                        self.dragging_widget_id = Some(*id);
                    }
                }
                // FloatLayout（非模态悬浮窗慢速路径：首次拖拽/缩放移动时补登记拖拽目标）
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    if fl.is_dragging || fl.is_resizing {
                        any_dragging = true;
                        fl.handle_mouse_move(x, y);
                        let overlay = fl.create_overlay_entry(*id, self.window_width, self.window_height);
                        overlay_actions.push(OverlayAction::Register(overlay));
                        self.dragging_widget_id = Some(*id);
                    }
                }
                // SpeedDial（浮层 FAB 慢速路径：按下触发器后的首次移动，判定拖动并补登记拖拽目标）
                if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    if sd.is_gesturing() {
                        any_dragging = true;
                        let so = sd.scroll_offset;
                        if sd.handle_drag(x, y + so) {
                            let overlay = sd.create_overlay_entry(*id);
                            overlay_actions.push(OverlayAction::Register(overlay));
                        }
                        self.dragging_widget_id = Some(*id);
                    }
                }

                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.is_dragging {
                        any_dragging = true;
                        use crate::operation::hoverable::Hoverable;
                        let old_ratio = splitter.split_ratio;
                        splitter.handle_mouse_move(x, y);
                        // S3：拖动实时派发 @input（比例变化才发，慢速路径）
                        if (splitter.split_ratio - old_ratio).abs() > 1e-4 {
                            events.push(Event::new(EventType::Input, *id).with_value(splitter.split_ratio));
                        }
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    } else if splitter.has_children() {
                        // S1：子件拖拽转发（慢速路径）
                        if splitter.handle_content_drag(x, y, render) {
                            any_dragging = true;
                            self.dirty_widgets.insert(*id);
                            self.dragging_widget_id = Some(*id);
                            events.extend(splitter.take_pending_events());
                        }
                    }
                }
                // ScrollView: 滑块拖拽
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.is_thumb_dragging {
                        any_dragging = true;
                        scroll.handle_thumb_drag(y);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                        // 采捕内部 Select 因滚动强制收起后冒泡的 Unregister 请求
                        for req in scroll.take_pending_overlay() {
                            if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                scroll_inner_unregs.push(sid);
                            }
                        }
                        // 拖拽滚动偏移变化冒泡的 @scroll 合入事件队列
                        events.extend(scroll.take_pending_events());
                        // M7 #14：慢速路径 thumb drag 后更新 Html 叠加层
                        Self::update_html_overlay_for_scroll(&*scroll);
                        Self::update_video_overlay_for_scroll(&*scroll);
                    } else if scroll.is_thumb_dragging_x {
                        any_dragging = true;
                        scroll.handle_thumb_drag_x(x);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                        // 采捕内部 Select 因横向滚动强制收起后冒泡的 Unregister 请求
                        for req in scroll.take_pending_overlay() {
                            if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                scroll_inner_unregs.push(sid);
                            }
                        }
                        events.extend(scroll.take_pending_events());
                        // M7 #14：横向滚动后更新 Html 叠加层（慢速路径）
                        Self::update_html_overlay_for_scroll(&*scroll);
                        Self::update_video_overlay_for_scroll(&*scroll);
                    } else {
                        // 内部 Slider/Splitter 拖拽：转发给 ScrollView，实时重绘并冒泡 @input
                        let (inner_dragging, inputs) = scroll.handle_content_drag(x, y, render);
                        if inner_dragging {
                            any_dragging = true;
                            self.dirty_widgets.insert(*id);
                            self.dragging_widget_id = Some(*id);
                            for (tid, val) in inputs {
                                events.push(Event::new(EventType::Input, tid).with_value(val));
                            }
                        }
                        // 回收内部 Canvas 拖拽冒泡的 @mousedrag
                        events.extend(scroll.take_pending_events());
                    }
                }
            }
        }
        // 延迟执行 Overlay 操作
        for action in overlay_actions {
            match action {
                OverlayAction::Register(entry) => self.register_overlay(entry),
                OverlayAction::Unregister(id) => self.unregister_overlay(id),
            }
        }
        for sid in scroll_inner_unregs {
            self.overlay_inner_sources.remove(&sid);
            self.unregister_overlay(sid);
        }
        // Canvas hover：无任何组件处于拖拽态时（纯光标移动），命中顶层画布矩形即派发 @mousemove
        // （值为画布局部坐标 "x,y"），供应用层实现光标准星 / 实时读数等悬停交互。与 @mousedrag
        // 不同，hover 不登记拖拽目标、不置拖拽态；Canvas 组件本身保持无状态。
        if !any_dragging {
            for (id, widget) in self.widgets.iter() {
                let hit = if let Ok(w) = widget.lock() {
                    w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>()
                        .filter(|c| x >= c.x && x <= c.x + c.width && y >= c.y && y <= c.y + c.height)
                        .map(|c| (x - c.x, y - c.y, c.event_throttle_ms))
                } else {
                    None
                };
                if let Some((lx, ly, throttle)) = hit {
                    // hover @mousemove 前缘节流（与 @mousedrag 同策略，共用时间戳表）：throttle=0 立即派发，
                    // 否则距上次派发不足间隔的移动点丢弃。hover 无“抬起终值”事件，故限频确会丢弃中间读数。
                    let dispatch = if throttle == 0 {
                        true
                    } else {
                        let now = crate::common::time_compat::Instant::now();
                        match self.canvas_event_last_at.get(id) {
                            Some(prev) => now.duration_since(*prev).as_millis() as u64 >= throttle,
                            None => true,
                        }
                    };
                    if dispatch {
                        self.canvas_event_last_at.insert(*id, crate::common::time_compat::Instant::now());
                        events.push(Event::new(EventType::MouseMove, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                    }
                    break;
                }
            }

            // MouseArea hover（仿 QML containsMouse 状态机）：纯光标移动时，找出当前命中的
            // hover-enabled 区域，据此派发 @mouseenter/@mouseleave（进入/离开转换）与
            // @mousemove（位置变化，前缘节流）。无命中则对上一区域补发 @mouseleave。
            let mut now_hover: Option<u64> = None;
            let mut now_local: Option<(f32, f32)> = None;
            let mut now_throttle: u64 = 0;
            for (id, widget) in self.widgets.iter() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(area) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>() {
                        if !area.hover_active() {
                            continue;
                        }
                        if let Some((lx, ly)) = area.try_hover(x, y) {
                            now_hover = Some(*id);
                            now_local = Some((lx, ly));
                            now_throttle = area.event_throttle_ms;
                        } else {
                            area.contains_mouse = false;
                        }
                    }
                }
            }
            if now_hover != self.mouse_area_hover {
                if let Some(prev) = self.mouse_area_hover {
                    events.push(Event::new(EventType::MouseLeave, prev));
                }
                if let Some(cur) = now_hover {
                    events.push(Event::new(EventType::MouseEnter, cur));
                }
                self.mouse_area_hover = now_hover;
            }
            if let (Some(cur), Some((lx, ly))) = (now_hover, now_local) {
                let dispatch = if now_throttle == 0 {
                    true
                } else {
                    let now = crate::common::time_compat::Instant::now();
                    match self.canvas_event_last_at.get(&cur) {
                        Some(prev) => now.duration_since(*prev).as_millis() as u64 >= now_throttle,
                        None => true,
                    }
                };
                if dispatch {
                    self.canvas_event_last_at.insert(cur, crate::common::time_compat::Instant::now());
                    events.push(Event::new(EventType::MouseMove, cur).with_value(format!("{:.1},{:.1}", lx, ly)));
                }
            }
        }
        (any_dragging, events)
    }

    /// M34·H2 悬停派发门面：**双趟**跑。
    ///
    /// 第一趟原样跑（不作用域）：它担着「有模态 Overlay 时清除基础层全部 hover」这段专用逻辑
    /// （单趟换表就跑不到基础层，旧高亮会永久留在抽屉背面的内容上）。
    /// 第二趟在作用域里跑：子件此刻才在主表，通用 hover 循环能点亮它们（含光标形状自述）。
    /// 两趟不互相重复：第一趟里子件不在主表、通用循环够不到；第二趟里宿主自身条目透明。
    pub fn handle_mouse_move(&mut self, x: f32, y: f32) -> Vec<Event> {
        let mut events = self.handle_mouse_move_inner(x, y);
        if let Some(host) = self.scope_host_at(x, y, false) {
            if self.begin_host_scope(host) {
                events.extend(self.handle_mouse_move_inner(x, y));
                self.end_host_scope();
            }
        }
        events
    }

    fn handle_mouse_move_inner(&mut self, x: f32, y: f32) -> Vec<Event> {
        // M16：内容宿主（Tab/ScrollView/Splitter/Dialog）的子件在移动/拖拽中冒泡的语义事件
        //（@input/@change）经返回值上交，由 app.rs 与拖拽事件同路派发。
        let mut events: Vec<Event> = Vec::new();
        // M16·②：光标意图每轮先清零，由命中循环里自述 `cursor_shape` 的组件填上；
        // 各早退分支（模态 Overlay / ColorPicker 拖拽续传）保持 None = 回落系统默认光标。
        self.cursor_shape = None;
        // ColorPicker 拖拽续传：面板滑条按下后鼠标可能移出 Overlay bounds，
        // 若仍在拖拽则直接把移动喂给组件并提前返回，绕过下方
        // mouse_in_overlay / has_blocking_overlay 等早退分支
        if let Some((cp_id, widget)) = self.find_open_color_picker() {
            let dragging = widget.lock().ok()
                .and_then(|w| w.as_any().downcast_ref::<crate::component::widget::color_picker::ColorPicker>().map(|cp| cp.is_dragging()))
                .unwrap_or(false);
            if dragging {
                if let Ok(mut w) = widget.lock() {
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        let (base_changed, panel_changed) = cp.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(cp_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                }
                return events;
            }
        }
        // 如果有模态 overlay（如 Dialog），只处理 overlay 内的鼠标移动
        let has_modal_overlay = self.overlay_entries.iter().any(|entry| {
            // M34·H2 双趟的第二趟（作用域内）：宿主自身条目不算模态遮挡，否则本分支会抢在
            // 通用 hover 循环前 return，抽屉里的子件永远亮不起来。
            if self.is_scope_host(entry.source_id) {
                return false;
            }
            // 模态 overlay 的 click_fn 对整个窗口返回 true
            (entry.click_fn)(0.0, 0.0) && (entry.click_fn)(f32::MAX, f32::MAX)
        });

        if has_modal_overlay {
            // 模态 overlay 存在时，只更新 Dialog/Popup 的 hover 状态
            for (id, widget) in self.widgets.iter() {
                let mut need_dirty = false;
                if let Ok(mut w) = widget.lock() {
                    if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                        if dialog.is_visible {
                            let was_hovered = dialog.is_hovered;
                            dialog.handle_mouse_move(x, y);
                            if was_hovered != dialog.is_hovered {
                                need_dirty = true;
                            }
                        }
                    }
                    if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                        if drawer.is_visible {
                            let was_hovered = drawer.is_hovered;
                            drawer.handle_mouse_move(x, y);
                            if was_hovered != drawer.is_hovered {
                                need_dirty = true;
                            }
                        }
                    }
                    if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                        if popup.is_visible {
                            let was_hovered = popup.is_hovered;
                            popup.handle_mouse_move(x, y);
                            if was_hovered != popup.is_hovered {
                                need_dirty = true;
                            }
                        }
                    }
                    // 清除基础层组件的 hover 状态（鼠标被模态 overlay 拦截）
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_hovered {
                            input.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_hovered {
                            textarea.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_hovered || rich.toolbar_hot.is_some() {
                            rich.is_hovered = false;
                            rich.toolbar_hot = None;
                            need_dirty = true;
                        }
                    }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        if button.is_hovered {
                            button.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        if slider.is_hovered {
                            use crate::operation::hoverable::Hoverable;
                            slider.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    }
                    if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                        if pg.clear_hover() {
                            need_dirty = true;
                        }
                    }
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        if cp.is_hovered && !cp.is_expanded {
                            cp.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                        if ca.is_hovered && !ca.is_expanded {
                            ca.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        if ts.is_hovered && !ts.is_expanded {
                            ts.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        use crate::operation::hoverable::Hoverable;
                        if tab.is_hovered() {
                            tab.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    }
                }
                if need_dirty {
                    self.dirty_widgets.insert(*id);
                }
            }
            return events;
        }

        // 顶层 MenuBar「滑过即展开」：早于 mouse_in_overlay / has_blocking_overlay 分支执行，
        // 使菜单已展开时滑过相邻顶级菜单（其不在下拉面板 bounds 内）仍能切换、指针离开
        // 菜单栏与面板时收起。Modal overlay 存在时已在上方分支 return，故不会误触。
        // 循环持有 self.widgets 借用，仅收集动作，循环后统一应用 Overlay 注册/注销。
        {
            let mut mb_actions: Vec<(u64, Option<OverlayEntry>, bool)> = Vec::new();
            for (id, widget) in self.widgets.iter() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                        menu_bar.scroll_offset = 0.0;
                        let (base_changed, panel_changed, action) = menu_bar.handle_mouse_move(x, y, *id);
                        if base_changed {
                            self.dirty_widgets.insert(*id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                        match action {
                            crate::component::widget::menu_bar::MenuBarHoverAction::Register(entry) => {
                                mb_actions.push((*id, Some(entry), false));
                            }
                            crate::component::widget::menu_bar::MenuBarHoverAction::Unregister => {
                                mb_actions.push((*id, None, true));
                            }
                            crate::component::widget::menu_bar::MenuBarHoverAction::None => {}
                        }
                    }
                }
            }
            for (id, register, unregister) in mb_actions {
                if let Some(entry) = register {
                    self.register_overlay(entry);
                }
                if unregister {
                    self.unregister_overlay(id);
                    // 收起需全量重绘以擦除残留下拉面板（与点击收起路径一致）
                    self.needs_full_render = true;
                }
            }
        }

        // 检查鼠标是否在 overlay 区域内，如果是则不传播到基础层
        let mouse_in_overlay = self.overlay_entries.iter().any(|entry| {
            // Tooltip 气泡对悬停穿透：不短路鼠标移动，基础层继续正常处理 hover
            //（否则光标离开目标区后气泡永远无法注销）
            if self.is_tooltip_overlay(entry.source_id) {
                return false;
            }
            // M34·H2 作用域内宿主自身条目透明（Drawer bounds 全窗，不跳过则子件拿不到 hover）
            if self.is_scope_host(entry.source_id) {
                return false;
            }
            let (bx, by, bw, bh) = entry.bounds;
            x >= bx && x <= bx + bw && y >= by && y <= by + bh
        });

        if mouse_in_overlay {
            // 鼠标在 overlay 区域内，只处理 overlay 相关组件的 hover（含内部 Select）
            if let Some((select_id, widget)) = self.find_expanded_select() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = select.is_hovered;
                        let was_hovered_index = select.get_hovered_index();
                        // 屏幕坐标换算为内容坐标（内部 Select 需加回滚动偏移）
                        let so = select.scroll_offset;
                        select.handle_mouse_move(x, y + so);
                        let is_hovered = select.is_hovered;
                        let is_hovered_index = select.get_hovered_index();
                        if was_hovered != is_hovered {
                            self.dirty_widgets.insert(select_id);
                        }
                        if was_hovered_index != is_hovered_index {
                            self.overlay_dirty = true;
                        }
                    }
                }
            }

            // 展开的 DatePicker 面板 hover（单元格/月份按钮变化只重绘 Overlay 层）
            if let Some((dp_id, widget)) = self.find_expanded_date_picker() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                        let (base_changed, panel_changed) = datepicker.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(dp_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                }
            }

            // 展开的 ColorPicker：面板 hover/拖拽更新只重绘 Overlay 层
            if let Some((cp_id, widget)) = self.find_open_color_picker() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        let (base_changed, panel_changed) = cp.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(cp_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                }
            }

            // 展开的 Cascader：面板行 hover 更新只重绘 Overlay 层
            if let Some((ca_id, widget)) = self.find_open_cascader() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                        let (base_changed, panel_changed) = ca.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(ca_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                }
            }

            // 展开的 TreeSelect：面板行 hover 更新只重绘 Overlay 层
            if let Some((ts_id, widget)) = self.find_open_tree_select() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        let (base_changed, panel_changed) = ts.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(ts_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                }
            }

            // 展开的 MenuBar：顶级菜单悬停 + 下拉项悬停（下拉项变化只重绘 Overlay 层）
            if let Some((mb_id, widget)) = self.find_expanded_menu_bar() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                        let (base_changed, panel_changed, _action) = menu_bar.handle_mouse_move(x, y, mb_id);
                        if base_changed {
                            self.dirty_widgets.insert(mb_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                }
            }

            // 展开的 SpeedDial：子项悬停高亮（悬停变化只重绘 Overlay 层，不重注册）
            if let Some((sd_id, widget)) = self.find_expanded_speed_dial() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(speed_dial) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                        let (base_changed, panel_changed) = speed_dial.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(sd_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                }
            }

            // 打开的上下文菜单（ContextMenu）：菜单项悬停高亮 + 级联子菜单展开。
            // 悬停/展开路径变化时以新 bounds 重注册 Overlay（子面板可能超出原并集矩形）。
            {
                let mut menu_refresh: Vec<u64> = Vec::new();
                for (pid, widget) in self.widgets.iter() {
                    if let Ok(w) = widget.lock() {
                        if let Some(menu) = w.as_any().downcast_ref::<crate::component::widget::context_menu::ContextMenu>() {
                            if menu.is_visible && !menu.items.is_empty()
                                && menu.update_menu_hover(x, y, self.window_width, self.window_height) {
                                menu_refresh.push(*pid);
                            }
                        }
                    }
                }
                // 仅当确有 ContextMenu 需要刷新时才标脏并重注册，避免常驻 FAB 每次悬停
                // 移动都强制走 Overlay 整屏重合成路径造成高频抖动。
                if !menu_refresh.is_empty() {
                    for pid in menu_refresh {
                        let entry = {
                            match self.widgets.get(&pid) {
                                Some(widget) => {
                                    if let Ok(w) = widget.lock() {
                                        w.as_any().downcast_ref::<crate::component::widget::context_menu::ContextMenu>()
                                            .map(|m| m.create_overlay_entry(pid, self.window_width, self.window_height))
                                    } else { None }
                                }
                                None => None,
                            }
                        };
                        if let Some(e) = entry {
                            self.register_overlay(e);
                        }
                    }
                    self.overlay_dirty = true;
                }
            }

            // 鼠标在 overlay 区域内，清除所有基础层组件的 hover 状态
            for (id, widget) in self.widgets.iter() {
                let mut need_dirty = false;
                if let Ok(mut w) = widget.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_hovered {
                            input.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_hovered {
                            textarea.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_hovered || rich.toolbar_hot.is_some() {
                            rich.is_hovered = false;
                            rich.toolbar_hot = None;
                            need_dirty = true;
                        }
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        if slider.is_hovered {
                            use crate::operation::hoverable::Hoverable;
                            slider.handle_mouse_move(-1.0, -1.0); // 移出区域
                            need_dirty = true;
                        }
                    }
                    if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                        if pg.clear_hover() {
                            need_dirty = true;
                        }
                    }
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        if cp.is_hovered && !cp.is_expanded {
                            cp.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                        if ca.is_hovered && !ca.is_expanded {
                            ca.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        if ts.is_hovered && !ts.is_expanded {
                            ts.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        if button.is_hovered {
                            button.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        use crate::operation::hoverable::Hoverable;
                        if tab.is_hovered() {
                            tab.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    }
                }
                if need_dirty {
                    self.dirty_widgets.insert(*id);
                }
            }

            return events;
        }

        // overlay 刚移除后，跳过基础层 hover 处理，避免鼠标在原 overlay 区域触发误 hover
        if self.skip_next_base_hover {
            self.skip_next_base_hover = false;
            return events;
        }

        // 如果有非模态 overlay 存在（如 Select 展开），清除基础层组件的 hover 状态
        // 避免鼠标在非 overlay 区域移动时给基础层组件设置 hover。
        // Tooltip 气泡 Overlay 除外：它必须保持悬停穿透，否则气泡永不能注销。
        if self.has_blocking_overlay() && !has_modal_overlay {
            for (id, widget) in self.widgets.iter() {
                let mut need_dirty = false;
                if let Ok(mut w) = widget.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_hovered {
                            input.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_hovered {
                            textarea.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_hovered || rich.toolbar_hot.is_some() {
                            rich.is_hovered = false;
                            rich.toolbar_hot = None;
                            need_dirty = true;
                        }
                    }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        if button.is_hovered {
                            button.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        if slider.is_hovered {
                            use crate::operation::hoverable::Hoverable;
                            slider.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    }
                    if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                        if pg.clear_hover() {
                            need_dirty = true;
                        }
                    }
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        if cp.is_hovered && !cp.is_expanded {
                            cp.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                        if ca.is_hovered && !ca.is_expanded {
                            ca.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        if ts.is_hovered && !ts.is_expanded {
                            ts.is_hovered = false;
                            need_dirty = true;
                        }
                    }
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        use crate::operation::hoverable::Hoverable;
                        if tab.is_hovered() {
                            tab.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    }
                }
                if need_dirty {
                    self.dirty_widgets.insert(*id);
                }
            }
            return events;
        }

        // 仅遍历"需要处理鼠标事件"的组件（懒缓存），跳过 Image/Divider 等无鼠标逻辑的组件，
        // 将每次鼠标移动的遍历与 downcast 开销从 O(全部widget) 降到 O(可交互widget)。
        // 收集 ScrollView 内部冒泡的 Overlay 请求（Tooltip 气泡注册/注销等）延迟到循环外
        // 应用（循环持有 self.widgets 借用，不能直接调 self.register_overlay）。
        let mut scroll_inner_regs: Vec<(u64, Option<WidgetPtr>, OverlayEntry)> = Vec::new();
        let mut scroll_inner_unregs: Vec<u64> = Vec::new();
        // M16·②：本轮光标形状（首个表态的组件生效；同一时刻只可能有一个组件处于悬停）。
        let mut cursor: Option<crate::operation::cursor::CursorShape> = None;
        // 本轮光标命中的顶层 Tooltip id（供循环后与 base_tooltip_hover 比较做注册/注销跃变）。
        let mut now_tooltip: Option<u64> = None;
        let mouse_ids = self.mouse_handled_ids();
        for id in &mouse_ids {
            if let Some(widget) = self.widgets.get(id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    let was_hovered = input.is_hovered;
                    let (wx, wy) = (input.x, input.y);
                    let (ww, wh) = (input.width, input.height);
                    let is_hovered = !input.is_disabled && x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;

                    if was_hovered != is_hovered {
                        input.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    let was_hovered = textarea.is_hovered;
                    let (wx, wy) = textarea.get_position();
                    let (ww, wh) = textarea.get_size();
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    if was_hovered != is_hovered {
                        textarea.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    let was_hovered = rich.is_hovered;
                    let (wx, wy) = rich.get_position();
                    let (ww, wh) = rich.get_size();
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    let hot = if is_hovered { rich.toolbar_hit(x, y) } else { None };
                    let hot_changed = rich.toolbar_hot != hot;
                    let grid_before = rich.table_grid_hot;
                    if rich.menu_open() { rich.update_menu_hot(x, y); }
                    if was_hovered != is_hovered || hot_changed || rich.table_grid_hot != grid_before {
                        rich.is_hovered = is_hovered;
                        rich.toolbar_hot = hot;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    let was_hovered = slider.is_hovered;
                    use crate::operation::hoverable::Hoverable;
                    slider.handle_mouse_move(x, y);
                    if was_hovered != slider.is_hovered || slider.is_dragging {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    let was_hovered = splitter.is_hovered;
                    use crate::operation::hoverable::Hoverable;
                    splitter.handle_mouse_move(x, y);
                    if was_hovered != splitter.is_hovered || splitter.is_dragging {
                        self.dirty_widgets.insert(*id);
                    }
                    // M16：回收嵌套层/面板内子件移动中冒泡的 @input（内层条拖拽走本路径）
                    events.extend(splitter.take_pending_events());
                }

                if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                    let old_hovered = calendar.hovered_cell;
                    calendar.handle_mouse_move(x, y);
                    if old_hovered != calendar.hovered_cell {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(carousel) = w.as_any_mut().downcast_mut::<crate::component::widget::carousel::Carousel>() {
                    let old_hover_prev = carousel.hover_prev;
                    let old_hover_next = carousel.hover_next;
                    let old_hover_dot = carousel.hover_dot;
                    carousel.handle_mouse_move(x, y);
                    if old_hover_prev != carousel.hover_prev || old_hover_next != carousel.hover_next || old_hover_dot != carousel.hover_dot {
                        self.dirty_widgets.insert(*id);
                    }
                }

                // Pagination hover 高亮：卡片背景不透明自覆盖，增量重绘无残影风险
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    if pg.handle_move(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                    let (base_changed, panel_changed) = datepicker.handle_mouse_move(x, y);
                    if base_changed {
                        self.dirty_widgets.insert(*id);
                    }
                    if panel_changed {
                        self.overlay_dirty = true;
                    }
                }

                // ColorPicker 色块 hover（面板内交互经 Overlay 分支/拖拽续传处理）
                if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                    let (base_changed, panel_changed) = cp.handle_mouse_move(x, y);
                    if base_changed {
                        self.dirty_widgets.insert(*id);
                    }
                    if panel_changed {
                        self.overlay_dirty = true;
                    }
                }

                // Cascader 输入框 hover（面板内交互经 Overlay 分支处理）
                if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                    let (base_changed, panel_changed) = ca.handle_mouse_move(x, y);
                    if base_changed {
                        self.dirty_widgets.insert(*id);
                    }
                    if panel_changed {
                        self.overlay_dirty = true;
                    }
                }

                // TreeSelect 输入框 hover（面板内交互经 Overlay 分支处理）
                if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                    let (base_changed, panel_changed) = ts.handle_mouse_move(x, y);
                    if base_changed {
                        self.dirty_widgets.insert(*id);
                    }
                    if panel_changed {
                        self.overlay_dirty = true;
                    }
                }

                if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>() {
                    let old_hovered = collapse.hovered_header;
                    collapse.handle_mouse_move(x, y);
                    if old_hovered != collapse.hovered_header {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    let was_hovered = button.is_hovered;
                    let (wx, wy) = (button.x, button.y);
                    let (ww, wh) = (button.width, button.height);
                    let is_hovered = !button.is_disabled && x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    
                    if was_hovered != is_hovered {
                        button.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(link) = w.as_any_mut().downcast_mut::<crate::component::widget::link::Link>() {
                    let was_hovered = link.is_hovered;
                    link.handle_hover(x, y);
                    if was_hovered != link.is_hovered {
                        self.dirty_widgets.insert(*id);
                    }
                }
                
                if let Some(label) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>() {
                    let was_hovered = label.is_hovered;
                    let (wx, wy) = (label.x, label.y);
                    let (ww, wh) = (label.width, label.height);
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    
                    if was_hovered != is_hovered {
                        label.is_hovered = is_hovered;
                        // 仅在 Label 有视觉 hover 效果时才触发重绘：
                        // 有背景（hover 会提亮）或配置了 hover_color/hover_bg_color。
                        // 无背景的纯文本 Label 渲染输出与 is_hovered 无关，不标脏即可避免无谓重绘。
                        if label.background_color.is_some()
                            || label.hover_color.is_some()
                            || label.hover_bg_color.is_some()
                        {
                            // 有背景 Label 的 hover 切换必须走【全量合成】，不能用无 Overlay 的增量
                            // 就地重绘（app.rs render_dirty_window 增量分支）：该分支把脏控件直接画在
                            // 保留的上一帧 pixmap 上，不先用父背景清底，指望控件用不透明矩形自覆盖。但
                            // Label 背景矩形以 self.opacity 为 alpha，半透明（<255）时盖不住旧像素；即便
                            // 不透明，其抗锯齿外缘一圈 coverage<1、字形边缘也会探出矩形，残留旧帧。于是
                            // 每次 hover 进入/离开都在旧背景+旧字形上再叠一层 → 逐次累积：背景越 hover
                            // 越深、文字边缘发虚重影（叠加副作用）。置 needs_full_render 令整棵树从父背景
                            // 重刷一帧，彻底消除叠印。clear_dirty 每次 present 后复位，属一次性触发。
                            self.needs_full_render = true;
                        }
                    }
                }
                
                if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                    let was_hovered = checkbox.is_hovered;
                    let (wx, wy) = (checkbox.x, checkbox.y);
                    let (ww, wh) = (checkbox.width, checkbox.height);
                    let is_hovered = !checkbox.is_disabled && x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;

                    if was_hovered != is_hovered {
                        checkbox.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(switch) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                    let was_hovered = switch.is_hovered;
                    let (wx, wy) = (switch.x, switch.y);
                    let (ww, wh) = (switch.width, switch.height);
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;

                    if was_hovered != is_hovered {
                        switch.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    let was_hovered = select.is_hovered;
                    let display_h = select.wrap_content_height();
                    let is_hovered = x >= select.x && x <= select.x + select.width
                        && y >= select.y && y <= select.y + display_h;
                    if was_hovered != is_hovered {
                        select.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }
                
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                    let was_hovered = radio.is_hovered();
                    let was_hovered_index = radio.hovered_index;
                    use crate::operation::hoverable::Hoverable;
                    radio.handle_mouse_move(x, y);
                    if was_hovered != radio.is_hovered() || was_hovered_index != radio.hovered_index {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    let was_hovered = list.is_hovered();
                    let was_hovered_index = list.get_hovered_index();
                    use crate::operation::hoverable::Hoverable;
                    list.handle_mouse_move(x, y);
                    if was_hovered != list.is_hovered() || was_hovered_index != list.get_hovered_index() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let was_hovered = tree.is_hovered();
                    let was_hovered_row = tree.get_hovered_row_index();
                    use crate::operation::hoverable::Hoverable;
                    tree.handle_mouse_move(x, y);
                    if was_hovered != tree.is_hovered() || was_hovered_row != tree.get_hovered_row_index() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 悬停格变化才标脏：行 hover 高亮与单元格悬浮提示（超长文本全量显示）依赖此项。
                    if table.handle_mouse_move_changed(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    tab.handle_mouse_move(x, y);
                    // Tab hover 变化不标记 dirty，因为标题栏 hover 效果不值得重绘整个内容区域
                    // hover 效果会在下次 Tab 因其他原因被渲染时更新
                    // 转发鼠标移动到内容组件，只在状态变化时标记 dirty
                    if tab.handle_content_mouse_move(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                    // M16：回收页内 Splitter 拖拽实时冒泡的 @input（Tab 内容子件不在顶层 map，
                    // 其拖拽经移动路径驱动，故事件也由此上抛）
                    events.extend(tab.take_pending_events());
                }
                // ScrollView: 转发鼠标移动到内容组件（hover + 拖拽中的 Splitter/Slider）
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.viewport_width = self.window_width;
                    if scroll.handle_content_mouse_move(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                    // M16：回收内部子件移动中冒泡的语义事件（与抬起/拖拽路径同款）
                    events.extend(scroll.take_pending_events());
                    // 采捕内部 Tooltip 气泡等冒泡的 Overlay 注册/注销请求（循环后统一应用）
                    for req in scroll.take_pending_overlay() {
                        match req {
                            crate::component::widget::scrollview::InnerSelectOverlayReq::Register(entry) => {
                                let sid = entry.source_id;
                                let inner = scroll.find_widget_by_id(sid);
                                scroll_inner_regs.push((sid, inner, entry));
                            }
                            crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) => {
                                scroll_inner_unregs.push(sid);
                            }
                        }
                    }
                }
                // Badge: 转发鼠标移动到内部子组件（Button/Label hover）
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                    if badge.handle_content_mouse_move(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    dialog.handle_mouse_move(x, y);
                }
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    drawer.handle_mouse_move(x, y);
                }
                if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                    popup.handle_mouse_move(x, y);
                }
                // 底层 Tooltip 命中：矩形内含光标即候选（多个重叠取最后遍历到的，与后声明者
                // 绘于上层一致）。仅登记候选，实际注册/注销延到循环后做（循环持有 widgets 借用）。
                if w.as_any().downcast_ref::<crate::component::widget::tooltip::Tooltip>().is_some() {
                    let (tx, ty) = w.get_position();
                    let (tw, th) = w.get_size();
                    if x >= tx && x <= tx + tw && y >= ty && y <= ty + th {
                        now_tooltip = Some(*id);
                    }
                }
                // M22·B4③ 通用悬停出口：内置 downcast 臂覆盖不到的组件（B 通道自定义组件）
                // 按矩形命中结果自维护 hovered 态（`:hover` 伪类的取色前提）；返回 true = 跃变需重绘。
                // 内置组件未覆写 on_mouse_hover → no-op，零回归。
                if w.is_interactive() {
                    let (hx, hy) = w.get_position();
                    let (hw, hh) = w.get_size();
                    let hit = x >= hx && x <= hx + hw && y >= hy && y <= hy + hh;
                    if w.on_mouse_hover(hit) {
                        self.dirty_widgets.insert(*id);
                    }
                }
                // M16·②：本轮 hover 状态已由上面各分支刷新完毕，此处只读不判：
                // 组件按自身状态自述光标形状（容器会下钻子件），首个表态者即本轮意图。
                if cursor.is_none() {
                    cursor = w.cursor_shape();
                }
            }
            }
        }
        self.cursor_shape = cursor;
        // 底层（非 ScrollView）Tooltip 气泡：进入目标区注册 Overlay、离开注销（仅在跃变时动作，
        // 避免同一片区域每次微动都重注册）。与 ScrollView 内部 Tooltip 处理同构，区别是 Tooltip
        // 为全局注册表里的顶层 widget，x/y 已是窗口坐标，无需折算滚动偏移。
        if now_tooltip != self.base_tooltip_hover {
            if let Some(old) = self.base_tooltip_hover {
                if let Some(wptr) = self.widgets.get(&old) {
                    if let Ok(mut w) = wptr.lock() {
                        if let Some(tip) =
                            w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>()
                        {
                            tip.hide();
                        }
                    }
                    self.unregister_overlay(old);
                }
            }
            if let Some(nw) = now_tooltip {
                if let Some(wptr) = self.widgets.get(&nw) {
                    let entry = {
                        match wptr.lock() {
                            Ok(mut w) => w
                                .as_any_mut()
                                .downcast_mut::<crate::component::widget::tooltip::Tooltip>()
                                .map(|tip| {
                                    tip.window_width = self.window_width;
                                    tip.window_height = self.window_height;
                                    // 直接以完全不透明态显示（不做逐帧淡入，避免每帧重注册开销）。
                                    tip.fade_in_progress = 1.0;
                                    tip.is_fading = false;
                                    tip.is_visible = true;
                                    tip.create_overlay_entry(nw)
                                }),
                            Err(_) => None,
                        }
                    };
                    if let Some(e) = entry {
                        self.register_overlay(e);
                    }
                }
            }
            self.base_tooltip_hover = now_tooltip;
        }
        // 应用 ScrollView 内部冒泡的 Overlay 注册/注销请求（Tooltip 气泡等）。
        // 循环持有 self.widgets 借用，需延迟到这里；与点击路径同构。
        for (sid, inner, entry) in scroll_inner_regs {
            if let Some(inner) = inner {
                self.overlay_inner_sources.insert(sid, inner);
            }
            self.register_overlay(entry);
        }
        for sid in scroll_inner_unregs {
            self.overlay_inner_sources.remove(&sid);
            self.unregister_overlay(sid);
        }
        events
    }

    /// M16·②：当前汇总的光标形状意图（`None` = 无组件表态）。
    ///
    /// 只读快照，供不需去重的调用方查询；事件派发路径请用 [`Self::take_cursor_change`]。
    pub fn cursor_shape(&self) -> Option<crate::operation::cursor::CursorShape> {
        self.cursor_shape
    }

    /// M16·②：取出本轮**新变化**的光标形状：与上次已应用值相同则返 `None`（无需调 OS）。
    ///
    /// 去重状态放在注册表而非 `Window`：`Window` 由各平台 crate 以字面量构造（六处），
    /// 加字段会波及全部后端；而每视图一个注册表，天然按窗口隔离且可变。
    /// `None` 与 `Some(Default)` 视为同一意图（都是系统默认光标）。
    pub fn take_cursor_change(&mut self) -> Option<crate::operation::cursor::CursorShape> {
        let default = crate::operation::cursor::CursorShape::Default;
        let desired = self.cursor_shape.unwrap_or(default);
        let applied = self.cursor_applied.unwrap_or(default);
        if desired == applied {
            return None;
        }
        self.cursor_applied = self.cursor_shape;
        Some(desired)
    }

    /// M34·H2 字符输入门面：中点落在浮层内容子件上时在其作用域内跑。
    pub fn handle_char_input(&mut self, c: char) -> Vec<Event> {
        if let Some(host) = self.focused_host_id() {
            if self.begin_host_scope(host) {
                let events = self.handle_char_input_inner(c);
                self.end_host_scope();
                return events;
            }
        }
        self.handle_char_input_inner(c)
    }

    fn handle_char_input_inner(&mut self, c: char) -> Vec<Event> {
        let mut events = Vec::new();

        // ===== M33·K1 空格键盘激活：焦点件为 Button/Link/CheckBox/Switch/Radio 时合成一条 @click。
        // 这些件非文本编辑件（不在 space_activates_tag 的文本件里），下方本无字符处理分支，故不抢占打字。=====
        if c == ' ' {
            if let Some(fid) = self.focused_id {
                let activate = self
                    .find_tag_in_focus_source(fid)
                    .map(|t| crate::component::widget::focus_util::space_activates_tag(&t))
                    .unwrap_or(false);
                if activate && self.widget_is_clickable(fid) {
                    return vec![Event::new(EventType::Click, fid)];
                }
            }
        }

        // 优先检查展开的 filterable Select，截获键盘输入。
        // 必须连片段/ScrollView 内部件一起扫：它们的 id 不在 `widgets` 里，只在展开时经
        // `overlay_inner_sources` 登记一份指针；只扫顶层会漏掉「Select 写在片段里」这一最
        // 常见写法，表现为搜索框打字无反应、下拉列表不刷新。
        let filter_targets = self.expanded_filterable_selects();
        // 是否存在展开的 filterable Select（决定是否需要跳过 Input/TextArea 的键盘处理）。
        // 必须在下面的遍历循环之前一次性计算：循环体持有某个 widget 的锁后再遍历并 lock
        // 同一批 widgets，会对同一个非重入 std::sync::Mutex 二次加锁 → 自死锁
        // （表现为在输入框里打字时界面卡死）。
        let has_filterable_select = !filter_targets.is_empty();
        for (id, widget) in filter_targets {
            let mut typed: Option<(String, bool)> = None;
            if let Ok(mut w) = widget.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    if select.is_expanded && select.is_filterable {
                        let byte_idx = select.filter_text.char_indices()
                            .nth(select.filter_cursor)
                            .map(|(i, _)| i)
                            .unwrap_or(select.filter_text.len());
                        select.filter_text.insert(byte_idx, c);
                        select.filter_cursor += 1;
                        select.update_filtered_indices();
                        typed = Some((select.filter_text.clone(), select.filter_method.is_some()));
                    }
                }
            }
            if let Some((text, has_filter_method)) = typed {
                // 内部件的 id 不在 `widgets`，直接塞 `dirty_widgets` 画不出来，交由辅助方法
                // 反查宿主容器代标脏
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(text.clone()));
                // 如果有 filter_method，额外发出 Filter 事件
                if has_filter_method {
                    events.push(Event::new(EventType::Filter, id).with_value(text));
                }
            }
        }

        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                // 如果有展开的 filterable Select，跳过 Input/TextArea 的键盘处理
                if has_filterable_select {
                    continue;
                }

                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly && !input.is_disabled {
                        input.insert_char(c);
                        self.dirty_widgets.insert(*id);
                        let value = input.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && !textarea.is_readonly {
                        if c == '\n' || c == '\r' {
                            textarea.insert_newline();
                        } else {
                            textarea.insert_char(c);
                        }
                        self.dirty_widgets.insert(*id);
                        let value = textarea.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                }
                // Code：聚焦且非只读时接收可打印字符（换行经 handle_key_event 的 Enter 路径）。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    if code.is_focused && !code.readonly {
                        code.insert_char(c);
                        self.dirty_widgets.insert(*id);
                        let value = code.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                        // M21·E8：字符插入后光标右移，随全文之外再回报落点，供状态栏实时刷新行列。
                        events.push(Event::new(EventType::CursorChange, *id)
                            .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        // handle_char_input 内部处理 link 输入态与只读
                        rich.handle_char_input(c);
                        self.dirty_widgets.insert(*id);
                        let value = rich.plain_text();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                }
                // TabControl: 转发字符输入到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if tab.handle_char_input(c) {
                        self.dirty_widgets.insert(*id);
                        // 获取内容组件的值作为事件值
                        events.push(Event::new(EventType::Input, *id));
                        // M15·C2：回收页内 Code 等以子件 id 冒泡的 @input（DSL 声明在子件上的 handler）
                        events.extend(tab.take_pending_events());
                    }
                }
                // Pagination: 跳转输入框聚焦时接收数字字符（组件内部限长 5 位、仅数字）
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    if pg.on_char(c) {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                }
                // ScrollView: 转发字符输入到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.handle_char_input(c) {
                        self.dirty_widgets.insert(*id);
                        // 收集内部 Input 冒泡的 @input（携带实时文本，供片段内搜索框逐字过滤）
                        events.extend(scroll.take_pending_events());
                    }
                }
                // Splitter: S1 转发字符输入到聚焦的内容子组件（Input/TextArea）
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.handle_char_input(c) {
                        self.dirty_widgets.insert(*id);
                        events.extend(splitter.take_pending_events());
                    }
                }
                // Dialog / Drawer: 内容子件的打字在 M34·H2 作用域内已走通用链（子件已临时主表化），
                // 旧的「按类型 downcast 转发」臂因而作废——留着只会让同一次按键被派发两遍。
                // FloatLayout: 转发字符输入到聚焦的内容子组件（Input/TextArea），并刷新 Overlay 面板
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    if fl.is_visible && fl.handle_char_input(c) {
                        events.extend(fl.take_pending_events());
                        self.pending_overlay_reregister.insert(*id);
                    }
                }
                // Table: 编辑模式下的字符输入
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_editing() {
                        if table.handle_edit_char(c) {
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }
            }
        }
        events
    }

    /// M34·H2 按键派发门面：焦点在浮层内容子件上时在其作用域内跑通用按键链
    /// （Backspace/←→/Home/End/Ctrl+A・C・V・Z、下拉展开时的上下与输入过滤、Tab 遍历全部可用）。
    pub fn handle_key_event(&mut self, key: &str, mods: crate::event::KeyMods) -> Vec<Event> {
        if let Some(host) = self.focused_host_id() {
            if self.begin_host_scope(host) {
                let events = self.handle_key_event_inner(key, mods);
                self.end_host_scope();
                return events;
            }
        }
        self.handle_key_event_inner(key, mods)
    }

    fn handle_key_event_inner(&mut self, key: &str, mods: crate::event::KeyMods) -> Vec<Event> {
        
        
        let mut events = Vec::new();

        // ===== M33·K2 模态焦点域协调：按键入口先按各浮层当前 is_visible 对齐模态栈 =====
        // （对 Overlay churn 稳定；使本次 Tab 遍历封闭于栈顶作用域、并捕捉上一事件造成的开/关以归还焦点）。
        self.sync_modal_frames();

        // M34·H2 一次性快照「当前是否有展开的下拉/日期/颜色/级联/菜单面板」：Escape 应先收面板、
        // 而不是穿透去关宿主。必须在下方逐件循环**前**算好（循环内任何 `&self` 方法都会与
        // `self.widgets` 的借期碰撞），也因面板会在本轮被收起而必须取收起前的状态。
        let popup_panel_open = self.any_expanded_popup_panel();
        // Escape 关闭宿主时需在其关闭入口后清理其子件残留的下拉浮层（下方循环内不能调 &mut self 方法）
        let mut escape_close_host: Option<u64> = None;

        // ===== M33·K1 键盘焦点遍历拦截（Tab/Shift-Tab）+ 键盘激活（Enter）=====
        if key == "Tab" {
            // 放行合法吃 Tab 缩进的文本编辑器（Code/TextArea/RichEditor）→ 落到下方既有逐件 handle_key。
            if !self.focused_is_text_editor() {
                return self.handle_tab_navigation(!mods.shift);
            }
        } else if key == "Enter" {
            // 焦点件为 Button/Link 时合成一条 @click（键盘激活）；Select/Table/Tab 等 Enter
            // 语义由既有逐件/展开项处理负责，故不在 enter_activates_tag 内 → 零回归。
            if let Some(fid) = self.focused_id {
                let activate = self
                    .find_tag_in_focus_source(fid)
                    .map(|t| crate::component::widget::focus_util::enter_activates_tag(&t))
                    .unwrap_or(false);
                if activate && self.widget_is_clickable(fid) {
                    return vec![Event::new(EventType::Click, fid)];
                }
            }
        }

        // M15 A2 拖拽总线：Escape 取消进行中的内部 DnD（未在拖拽则返回空，零影响）。
        if key == "Escape" {
            events.extend(self.drag_cancel_events());
        }

        // 优先检查展开的 filterable Select，截获键盘输入。
        // 与 handle_char_input 同理：容器缓存的内容子件不在 `widgets` 里，必须用
        // `expanded_filterable_selects` 一并纳入，否则片段里的 Select 键盘完全失效。
        for (id, widget) in self.expanded_filterable_selects() {
            let mut just_collapsed = false;
            let mut change_events: Vec<Event> = Vec::new();
            let mut snapshot: Option<(String, bool)> = None;
            if let Ok(mut w) = widget.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    if select.is_expanded && select.is_filterable {
                        let handled = match key {
                            "Backspace" => {
                                if select.filter_cursor > 0 {
                                    select.filter_cursor -= 1;
                                    let byte_idx = select.filter_text.char_indices()
                                        .nth(select.filter_cursor)
                                        .map(|(i, _)| i)
                                        .unwrap_or(select.filter_text.len());
                                    select.filter_text.remove(byte_idx);
                                    select.update_filtered_indices();
                                    true
                                } else { false }
                            }
                            "Escape" => {
                                select.is_expanded = false;
                                select.is_focused = false;
                                select.reset_filter_state();
                                // 需要注销 overlay（通过 mark_overlay_reregister 会在 process 中发现 is_expanded=false 跳过注册）
                                // 直接标记 select_just_collapsed 让调用方处理 overlay 注销
                                just_collapsed = true;
                                true
                            }
                            "Enter" => {
                                // 选中当前 hover 的选项；hover 落在禁用项（或尚无 hover）时
                                // 退到可见列表里第一个可用项，全不可用则不动
                                let target_idx = select.enter_target();
                                if let Some(orig_idx) = target_idx {
                                    if select.filtered_indices.contains(&orig_idx) {
                                        if select.is_multiple {
                                            // 多选：切换该项并保持展开
                                            select.toggle_option(orig_idx);
                                            if let Some(cv) = select.take_pending_change() {
                                                change_events.push(Event::new(EventType::Change, id).with_value(cv));
                                            }
                                        } else {
                                            let old_index = select.selected_index;
                                            select.selected_index = orig_idx;
                                            select.is_expanded = false;
                                            select.reset_filter_state();
                                            just_collapsed = true;
                                            if old_index != orig_idx {
                                                change_events.push(Event::new(EventType::Change, id).with_value(select.get_selected_value().unwrap_or("")));
                                            }
                                        }
                                    }
                                } else if !select.is_multiple {
                                    // 没有匹配选项，收起
                                    select.is_expanded = false;
                                    select.reset_filter_state();
                                    just_collapsed = true;
                                }
                                true
                            }
                            "ArrowUp" => {
                                // 在过滤选项中向上移动 hover（跳过禁用项）
                                select.move_hover_by(-1);
                                true
                            }
                            "ArrowDown" => {
                                // 在过滤选项中向下移动 hover（跳过禁用项）
                                select.move_hover_by(1);
                                true
                            }
                            _ => false,
                        };
                        if handled {
                            snapshot = Some((select.filter_text.clone(), select.filter_method.is_some()));
                        }
                    }
                }
            }
            // 选项切换/选中产生的 @change 先于 @input 发出，与原事件顺序一致
            events.extend(change_events);
            if just_collapsed {
                self.select_just_collapsed = true;
            }
            if let Some((text, has_filter_method)) = snapshot {
                // 内部件不在 `widgets` 里，需反查宿主容器代标脏
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(text.clone()));
                if has_filter_method && key != "Escape" && key != "Enter" && key != "ArrowUp" && key != "ArrowDown" {
                    events.push(Event::new(EventType::Filter, id).with_value(text));
                }
            }
        }

        // 同上：必须在遍历循环之前一次性计算，避免循环体持锁时对同一 Mutex 二次加锁自死锁。
        // 内部 Select（片段/ScrollView 内）也要算进来，否则搜索时按键会被 Input 分支吞掉。
        let has_filterable_select = !self.expanded_filterable_selects().is_empty();

        // TreeSelect：Escape 收起展开的下拉树面板（注销 Overlay）
        if key == "Escape" {
            let mut ts_close_ids: Vec<u64> = Vec::new();
            for (id, widget) in self.widgets.iter() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        if ts.is_expanded {
                            ts.close_expanded();
                            self.dirty_widgets.insert(*id);
                            ts_close_ids.push(*id);
                        }
                    }
                }
            }
            if !ts_close_ids.is_empty() {
                for id in ts_close_ids {
                    self.overlay_inner_sources.remove(&id);
                    self.unregister_overlay(id);
                    self.needs_full_render = true;
                }
                return events;
            }
        }

        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                // 如果有展开的 filterable Select，跳过 Input/TextArea 的键盘处理
                if has_filterable_select {
                    continue;
                }

                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly && !input.is_disabled {
                        // 回车提交：派发 @confirm（event.value=当前文本）。
                        // 单行输入框不插入换行、文本未改变，故不标脏也不冒泡 @input。
                        if key == "Enter" {
                            events.push(Event::new(EventType::Confirm, *id).with_value(input.text.clone()));
                            continue;
                        }
                        // 其余按键（含 Ctrl+A/C/X/V 全选/复制/剪切/粘贴）统一交由组件处理。
                        if input.handle_key(key) {
                            self.dirty_widgets.insert(*id);
                            let value = input.text.clone();
                            events.push(Event::new(EventType::Input, *id).with_value(value));
                        }
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        if textarea.handle_key(key, mods) {
                            self.dirty_widgets.insert(*id);
                            let value = textarea.text.clone();
                            events.push(Event::new(EventType::Input, *id).with_value(value));
                        }
                    }
                }
                // Code：聚焦时处理退格/删除/回车/Tab/方向键等命名按键（可打印字符走 handle_char_input）。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    if code.is_focused {
                        if code.handle_key(key) {
                            self.dirty_widgets.insert(*id);
                            let value = code.text.clone();
                            events.push(Event::new(EventType::Input, *id).with_value(value));
                            // M21·E8：命名按键（方向键/Home/End/退格/回车等）后光标可能位移，
                            // 随全文之外再回报落点，供状态栏实时刷新行列（纯移动不改文本、不入撤销栈）。
                            events.push(Event::new(EventType::CursorChange, *id)
                                .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                        }
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        if rich.handle_key(key, mods) {
                            self.dirty_widgets.insert(*id);
                            let value = rich.plain_text();
                            events.push(Event::new(EventType::Input, *id).with_value(value));
                        }
                    }
                }
                // TabControl: 转发按键事件到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if tab.handle_key_event(key, mods) {
                        self.dirty_widgets.insert(*id);
                        events.push(Event::new(EventType::Input, *id));
                        for (tid, row, field, value) in tab.take_inner_table_commits() {
                            events.push(Event::new(EventType::Change, tid)
                                .with_item(row, format!("{}={}", field, value))
                                .with_value(value));
                        }
                        // M15·C2：回收页内 Code 命名按键（退格/回车/Tab 系）以子件 id 冒泡的 @input
                        events.extend(tab.take_pending_events());
                    }
                }
                // Pagination: 跳转框聚焦时的 Backspace/Enter/Escape（提交跳页派发 @change）
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    if pg.is_jumper_focused() {
                        let before = pg.current;
                        let changed = match key {
                            "Backspace" => pg.on_backspace(),
                            "Enter" => pg.on_enter(),
                            "Escape" => pg.on_escape(),
                            _ => false,
                        };
                        if changed {
                            self.dirty_widgets.insert(*id);
                            self.needs_full_render = true;
                            if pg.current != before {
                                let cur = pg.current;
                                events.push(Event::new(EventType::Change, *id).with_value(cur as f64));
                            }
                        }
                    }
                }
                // ScrollView: 转发按键事件到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.handle_key_event(key, mods) {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                        // 收集内部 Input 删除键冒泡的 @input（与打字一致，保证退格能更新搜索）
                        events.extend(scroll.take_pending_events());
                        // 内部 Table Enter 提交：以对应 Table 的 template_id 发出 @change
                        for (tid, row, field, value) in scroll.take_inner_table_commits() {
                            events.push(Event::new(EventType::Change, tid)
                                .with_item(row, format!("{}={}", field, value))
                                .with_value(value));
                        }
                    }
                }
                // Splitter: S1 转发按键到聚焦的内容子组件
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.handle_key_event(key, mods) {
                        self.dirty_widgets.insert(*id);
                        events.extend(splitter.take_pending_events());
                    }
                }
                // Dialog: Escape 兜底关闭（内容子件的按键在作用域主表里已由通用链处理，此处不再逐类型转发）
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    if dialog.is_visible && key == "Escape" && !popup_panel_open {
                        dialog.result = crate::component::widget::dialog::DialogResult::Close;
                        dialog.hide();
                        events.push(Event::new(EventType::Click, *id).with_value("close".to_string()));
                        events.push(Event::new(EventType::Close, *id));
                        // hide 后 is_visible=false：重注册流程会注销 Overlay 且不再重建，等效关闭
                        self.pending_overlay_reregister.insert(*id);
                        escape_close_host = Some(*id);
                    }
                }
                // Drawer: Escape 兜底关闭抽屉（同上，内容子件按键已由通用链在服务）
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    if drawer.is_visible && key == "Escape" && !popup_panel_open {
                        drawer.hide();
                        events.push(Event::new(EventType::Click, *id).with_value("close".to_string()));
                        events.push(Event::new(EventType::Close, *id));
                        // hide 后 is_visible=false：重注册流程会注销 Overlay 且不再重建，等效关闭
                        self.pending_overlay_reregister.insert(*id);
                        escape_close_host = Some(*id);
                    }
                }
                // FloatLayout: 转发按键到聚焦的内容子组件（非模态：Escape 不关闭，显隐只由 API/绑定驱动）
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    if fl.is_visible && fl.handle_key_event(key, mods) {
                        events.extend(fl.take_pending_events());
                        self.pending_overlay_reregister.insert(*id);
                    }
                }
                // Table: 编辑模式下的键盘处理
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_editing() {
                        if table.handle_edit_key(key) {
                            self.dirty_widgets.insert(*id);
                            if let Some((row, field, value)) = table.take_last_committed() {
                                events.push(Event::new(EventType::Change, *id)
                                    .with_item(row, format!("{}={}", field, value))
                                    .with_value(value));
                            }
                        }
                    }
                }
            }
        }
        // M34·H2 宿主因 Escape 关闭：其内容子件本轮展开的下拉/日期面板已随宿主隐去，
        // 不兼并清理就会成为孤儿浮层挂在 Overlay 层（既盖住下一轮点击，也无人能收起它）。
        if let Some(host) = escape_close_host {
            self.purge_host_child_overlays(host);
        }
        // ===== M33·K2 模态协调（事件末尾）：本次按键内若 Esc 关闭了对话框/抽屉（`dialog.hide()` 使 is_visible=false），
        // 此处弹帧并归还 opener 焦点，与下一事件入口的顶部协调互为补充。 =====
        self.sync_modal_frames();
        events
    }

    /// 向当前聚焦的文本输入组件（Input/TextArea/RichEditor）派发 `@keydown`，携带按键名 key。
    /// 仅生成事件供回调（快捷键、Esc 自定义关闭、实时拦截等），**不**改变组件文本状态
    /// （实际编辑仍由 `handle_key_event`/`handle_char_input` 完成，二者相互独立，一次按键只派发一次）。
    /// ScrollView 内部聚焦子组件经其 `pending_events` 冒泡（携带内部 template id）。
    pub fn dispatch_key_down(&mut self, key: &str) -> Vec<Event> {
        self.dispatch_key_scoped(EventType::KeyDown, key)
    }

    /// 向当前聚焦的文本输入组件派发 `@keyup`（松键），语义与 `dispatch_key_down` 对称。
    pub fn dispatch_key_up(&mut self, key: &str) -> Vec<Event> {
        self.dispatch_key_scoped(EventType::KeyUp, key)
    }

    /// M34·H2 键盘事件门面：`@keydown/@keyup` 不经过 `handle_key_event`，因而不会自动进入宿主作用域。
    /// 焦点在抽屉/对话框的内容子件上时（异步剪贴板、平台回调等也同此路）需同样子件临时主表化，
    /// 否则抽屉里的输入框能打字却收不到 `@keydown` 回调。
    fn dispatch_key_scoped(&mut self, ty: EventType, key: &str) -> Vec<Event> {
        if let Some(host) = self.focused_host_id() {
            if self.begin_host_scope(host) {
                let events = self.dispatch_key_event(ty, key);
                self.end_host_scope();
                return events;
            }
        }
        self.dispatch_key_event(ty, key)
    }

    /// 登记一个声明了 `@globalkeydown` 的组件 id（在 DSL 构建阶段调用）。
    pub fn mark_global_keydown(&mut self, id: u64) {
        self.global_keydown_widgets.insert(id);
    }

    /// 登记一个声明了 `@globalkeyup` 的组件 id。
    pub fn mark_global_keyup(&mut self, id: u64) {
        self.global_keyup_widgets.insert(id);
    }

    /// 追加一条编程式全局快捷键：(精确组合编码, 合成 widget id)。
    /// 合成 id 的回调处理函数名由调用方（WidgetFactory）登记到 callback_handlers，
    /// 本注册表只负责“命中即对合成 id 发事件”。
    pub fn add_global_shortcut(&mut self, combo: &str, synth_id: u64) {
        // 去重：同一组合再次注册时覆盖旧的合成 id，避免一次按键触发多个处理。
        self.global_shortcuts.retain(|(c, _)| c != combo);
        self.global_shortcuts.push((combo.to_string(), synth_id));
    }

    /// 应用内全局键盘派发：**不依赖任何组件聚焦**，只要窗口在前台收到按键即触发。
    /// - `ty` 为 `GlobalKeyDown` 时：向所有 `@globalkeydown` 组件发事件（携带按键供其内部 match），
    ///   并检查编程式快捷键 `global_shortcuts`，精确命中的组合向对应合成 id 发事件；
    /// - `ty` 为 `GlobalKeyUp` 时：仅向 `@globalkeyup` 组件派发。
    /// 产生的事件经 `WidgetFactory::dispatch_event` 按 (widget_id, 事件类型) 路由到 View 回调。
    pub fn dispatch_global_key(&mut self, key: &str, ty: EventType) -> Vec<Event> {
        let mut events = Vec::new();
        match ty {
            EventType::GlobalKeyDown => {
                for id in &self.global_keydown_widgets {
                    events.push(Event::new(ty, *id).with_value(key));
                }
                for (combo, synth_id) in &self.global_shortcuts {
                    if combo == key {
                        events.push(Event::new(ty, *synth_id).with_value(key));
                    }
                }
            }
            EventType::GlobalKeyUp => {
                for id in &self.global_keyup_widgets {
                    events.push(Event::new(ty, *id).with_value(key));
                }
            }
            _ => {}
        }
        events
    }

    /// keydown/keyup 共用派发实现：遍历组件树，向聚焦的可输入组件生成一个携带按键名的事件。
    fn dispatch_key_event(&mut self, ty: EventType, key: &str) -> Vec<Event> {
        let mut events = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_disabled {
                        events.push(Event::new(ty, *id).with_value(key));
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        events.push(Event::new(ty, *id).with_value(key));
                    }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        events.push(Event::new(ty, *id).with_value(key));
                    }
                } else if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    // 转发到 ScrollView 内部聚焦组件，命中后收集其冒泡的事件
                    if scroll.dispatch_key_event(ty, key) {
                        events.extend(scroll.take_pending_events());
                    }
                }
            }
        }
        events
    }

    pub fn update_scroll_offsets(&self, render: &mut dyn Render) {
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_disabled {
                        input.update_scroll_offset(render);
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        textarea.scroll_y = textarea.update_scroll(render);
                    } else {
                        // 对未聚焦的 textarea 也 clamp scroll_y，防止滚轮滚动超出范围
                        let max_scroll = textarea.max_scroll(render);
                        textarea.scroll_y = textarea.scroll_y.clamp(0.0, max_scroll);
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        rich.scroll_y = rich.update_scroll(render);
                    } else {
                        let max_scroll = rich.max_scroll(render);
                        rich.scroll_y = rich.scroll_y.clamp(0.0, max_scroll);
                    }
                }
                // TabControl: 转发滚动偏移更新到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    tab.update_scroll_offsets(render);
                }
                // ScrollView: 转发滚动偏移更新到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.update_scroll_offsets(render);
                }
            }
        }
    }

    /// M34·H2 滚轮派发门面：光标落在某个浮层面板内时**只**往该面板的子件上派（单趟互斥）。
    /// 旧行为里滚轮完全进不了抽屉，在抽屉里滚反而会把背面被遮住的 ScrollView/Table 滚走。
    pub fn handle_mouse_wheel(&mut self, x: f32, y: f32, delta_x: f32, delta_y: f32) -> Vec<Event> {
        if let Some(host) = self.scope_host_at(x, y, false) {
            if self.begin_host_scope(host) {
                let events = self.handle_mouse_wheel_inner(x, y, delta_x, delta_y);
                self.end_host_scope();
                return events;
            }
        }
        self.handle_mouse_wheel_inner(x, y, delta_x, delta_y)
    }

    fn handle_mouse_wheel_inner(&mut self, x: f32, y: f32, delta_x: f32, delta_y: f32) -> Vec<Event> {
        // delta_* 已由事件入口换算为「逻辑像素」，正值=向上滚；此处直接使用，不可再乘系数
        // （历史上此处又乘了一次 30，与 app 层的 ×30 叠加成每格 900px）。
        let mut events: Vec<Event> = Vec::new();

        // 最高优先级：若存在展开的 Select 且光标落在其下拉面板上，滚轮只滚动面板本身，
        // 绝不穿透到父级 ScrollView——否则面板（屏幕坐标快照）与其宿主 Select（随父滚动位移）
        // 会错位，露出未重绘的黑条。面板经共享原子读取偏移，重绘走 overlay-dirty 路径。
        if let Some((sid, widget)) = self.find_expanded_select() {
            let hit = {
                if let Ok(mut w) = widget.lock() {
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        // 屏幕坐标 -> 内容坐标（内部 Select 需加回父滚动偏移）
                        let cy = y + select.scroll_offset;
                        let display_h = select.wrap_content_height();
                        let list_y = select.y + display_h;
                        let list_h = select.dropdown_visible_height();
                        let in_list = x >= select.x && x <= select.x + select.width
                            && cy >= list_y && cy <= list_y + list_h;
                        if in_list && select.dropdown_scroll_max() > 0.0 {
                            select.scroll_dropdown_by(-delta_y);
                            Some(sid)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(id) = hit {
                self.mark_overlay_dirty();
                self.dirty_widgets.insert(id);
                return events;
            }
        }

        // 次高优先级：若存在展开的 TreeSelect 且光标落在其下拉树面板上，滚轮只滚动面板自身，
        // 绝不穿透到父级 ScrollView（否则面板屏幕快照与宿主随父滚动错位）。面板经共享原子
        // 读取偏移，重绘走 overlay-dirty 路径（与 Select 一致）。
        if let Some((sid, widget)) = self.find_open_tree_select() {
            let consumed = {
                if let Ok(mut w) = widget.lock() {
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        ts.handle_mouse_wheel(x, y, delta_y)
                    } else {
                        false
                    }
                } else {
                    false
                }
            };
            if consumed {
                self.mark_overlay_dirty();
                self.dirty_widgets.insert(sid);
                return events;
            }
        }

        // 收集 ScrollView 内部因滚动收起的 Select Overlay 注销请求：
        // 不能在循环内直接 self.unregister_overlay，否则与 self.widgets 借用冲突。
        let mut scroll_inner_unregs: Vec<u64> = Vec::new();
        // 本次滚轮是否已被某个溢出标签条（顶层 Tab）消费：消费后同一次派发不再让 ScrollView 滚动，
        // 否则光标停在标签条上滚标签时会莫名带动整页。
        // 必须先于主循环预扫：widgets 是无序表，若等到循环里才置位，排在 Tab 之前的 ScrollView 仍会先滚。
        let mut strip_consumed_wheel = false;
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    if tab.strip_can_hscroll()
                        && x >= tab.x && x <= tab.x + tab.width
                        && y >= tab.y && y < tab.y + tab.tab_height
                    {
                        strip_consumed_wheel = true;
                        break;
                    }
                }
            }
        }
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                // MouseArea 滚轮（QML onWheel）：命中区域矩形即派发 @wheel，值 "x,y,delta"
                // （局部坐标 + 已缩放滚动增量，正值=向上）。与 List/Table 等滚动消费互不影响。
                if let Some(area) = w.as_any().downcast_ref::<crate::component::widget::mouse_area::MouseArea>() {
                    if area.enabled && area.is_inside(x, y) {
                        let lx = x - area.x;
                        let ly = y - area.y;
                        events.push(Event::new(EventType::Wheel, *id)
                            .with_value(format!("{:.1},{:.1},{:.1}", lx, ly, delta_y)));
                    }
                }
                // D2：Scene3D 滚轮缩放——orbit 开启且光标命中视口矩形时消费本次滚轮
                //（delta_y 正值=向上滚=拉近，与 orbit_zoom 语义一致）
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if s3d.orbit_enabled
                        && x >= s3d.x && x <= s3d.x + s3d.width
                        && y >= s3d.y && y <= s3d.y + s3d.height
                    {
                        if s3d.orbit_zoom(delta_y) {
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    let (wx, wy) = (list.x, list.y);
                    let (ww, wh) = (list.width, list.height);
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 滑块正被拖拽（Android 触屏在滑块上合成滚轮）：吞弃本次滚轮增量，
                        // 避免与 1:1 拖拽落位叠加致 2 倍速（与 ScrollView is_thumb_dragging 门控同构）。
                        if !list.is_scrolling() {
                            list.scroll_by(delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let (wx, wy) = (tree.x, tree.y);
                    let (ww, wh) = (tree.width, tree.height);
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 滑块正被拖拽（Android 触屏在滑块上合成滚轮）：吞弃本次滚轮增量，
                        // 避免与 1:1 拖拽落位叠加致 2 倍速（与 List/ScrollView 门控同构）。
                        if !tree.is_scrolling() {
                            tree.scroll_by(delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 与 List/Tree 一致按光标矩形判定命中，否则滚轮落在窗口任意位置都会推动所有表格
                    let (wx, wy) = (table.x, table.y);
                    let (ww, wh) = (table.width, table.height);
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 滑块正被拖拽时吞弃合成滚轮增量（门控同 List），防与 1:1 拖拽落位叠加 2 倍速
                        if !table.is_scrollbar_dragging() {
                            // scroll_by 语义为「正值=向上」，与 delta_y 同向，此前取反导致方向相反
                            table.scroll_by(delta_y);
                            // 触控板横向手势：同时推动表格自带的横向滚动条（无溢出时自然失效）
                            table.scroll_x_by(delta_x);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    // 条带/内容区矩形按 tab-position 划分（Top 条带在顶 / Bottom 在底）
                    let (srx, sry, srw, srh) = tab.strip_rect();
                    let (cx, cy, cw, ch) = tab.content_rect();
                    if x >= srx && x <= srx + srw && y >= sry && y <= sry + srh {
                        // 标签条带内：滚轮横向滚动标签条（触控板横向优先，下滚=右移）。
                        // 只要标签条溢出就独占本次滚轮（到达边界后也不外泄），未溢出则不消费留给外层。
                        if tab.strip_can_hscroll() {
                            if tab.handle_strip_wheel(delta_x, delta_y) {
                                self.dirty_widgets.insert(*id);
                            }
                            strip_consumed_wheel = true;
                        }
                    } else if x >= cx && x <= cx + cw && y >= cy && y <= cy + ch {
                        // M15·C2：优先转发页内 Code 滚轮（Code 自持 scroll_y 纵向滚动），
                        // 未命中页内可滚子件时回退整页 scroll_offset（历史行为）
                        if !tab.handle_content_wheel(x, y, -delta_y) {
                            tab.handle_scroll(-delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.viewport_width = self.window_width;
                    if strip_consumed_wheel {
                        // 已被标签条消费，外层不滚动（也不进滚动条热区判定）
                    } else if scroll.is_inside(x, y) || scroll.is_in_scrollbar_zone(x, y) {
                        // 横向手势（触屏左右滑 / 触控板）：转发内层 Table 横滚，内层未消费则滚自身横向滚动条
                        scroll.handle_wheel_x(x, y, delta_x);
                        // 优先转发给内部可滚动组件，否则自身滚动（handle_content_wheel 约定正值=向下）
                        scroll.handle_content_wheel(x, y, -delta_y);
                        self.dirty_widgets.insert(*id);
                        // 采捕内部 Select 因滚动强制收起后冒泡的 Unregister 请求
                        for req in scroll.take_pending_overlay() {
                            if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                scroll_inner_unregs.push(sid);
                            }
                        }
                        // 滚动偏移变化冒泡的 @scroll（含嵌套内层上冒）合入事件队列
                        events.extend(scroll.take_pending_events());
                        // M7 #14：ScrollView 内嵌 Html 跟随滚动平移（更新 webview 叠加层位置/可见性）
                        Self::update_html_overlay_for_scroll(&*scroll);
                        Self::update_video_overlay_for_scroll(&*scroll);
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    let (wx, wy) = textarea.get_position();
                    let (ww, wh) = textarea.get_size();
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 滑块正被拖拽时吞弃合成滚轮增量（门控同 List），防与 1:1 拖拽落位叠加 2 倍速
                        if !textarea.is_scrollbar_dragging {
                            // 汇入渐进/惯性动画：delta_y 正值=向上 → scroll_y 减小；
                            // 内部含 max_scroll_cache 上下界钳制（只钳下界会文字消失）
                            textarea.handle_wheel_scroll(-delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    let (wx, wy) = code.get_position();
                    let (ww, wh) = code.get_size();
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 只读代码视图纵向滚动：delta_y 正值=向上 → scroll_y 减小（内部已钳制 [0, max]）
                        code.scroll_by(-delta_y);
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    let (wx, wy) = rich.get_position();
                    let (ww, wh) = rich.get_size();
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        if !rich.is_scrollbar_dragging {
                            // 同上：旧实现只钳下界（无上界），现经 handle_wheel_scroll 用渲染缓存钳双界
                            rich.handle_wheel_scroll(-delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                // Splitter：面板子件（如设计器左侧项目树 Tree、编辑区 Tab 页内 Code）不进主 self.widgets，
                // 上面各顶层分支都触达不到——按命中矩形下钻子件滚动（与按下下钻 `hit_content_child` 同族）。
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.handle_content_wheel(x, y, delta_x, delta_y) {
                        // 与 `tick_cursor_blink` 的 Splitter 分支同口径：只标脏宿主 Splitter、走增量重绘。
                        // Splitter::render → render_full 会先铺满面板背景覆盖整个组件矩形（天然擦净旧滚动
                        // 像素），再按面板裁剪重绘子件（Tree/Code）——滚动不残影。故无需 needs_full_render：
                        // 曾每滚轮格强制全量渲染（clear 整窗 + 全 registry 重绘 + ~48ms 全幅 present @2560×1680），
                        // 而滚动只改子件内部偏移、不改面板几何，增量帧（dirty_widgets 命中宿主 id）即足够且更省。
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
        // 循环外应用 Overlay 注销（避免与 self.widgets 借用冲突）
        for sid in scroll_inner_unregs {
            self.overlay_inner_sources.remove(&sid);
            self.unregister_overlay(sid);
        }
        events
    }

    /// 处理鼠标双击事件（主要用于 Table 双击编辑），返回需派发的 @change 事件
    /// M34·H2 双击派发门面：命中浮层内容子件时在其作用域内跑（抽屉里的 Table 双击编辑由此打通）。
    pub fn handle_mouse_dbclick(&mut self, x: f32, y: f32) -> Vec<Event> {
        if let Some(host) = self.scope_host_at(x, y, true) {
            if self.begin_host_scope(host) {
                let events = self.handle_mouse_dbclick_inner(x, y);
                self.end_host_scope();
                return events;
            }
        }
        self.handle_mouse_dbclick_inner(x, y)
    }

    fn handle_mouse_dbclick_inner(&mut self, x: f32, y: f32) -> Vec<Event> {
        let mut events = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                // MouseArea 双击（QML onDoubleClicked）：命中区域即派发 @doubleclick（局部坐标）
                if let Some(area) = w.as_any().downcast_ref::<crate::component::widget::mouse_area::MouseArea>() {
                    if area.enabled && area.accepts_left_press() && area.is_inside(x, y) {
                        let lx = x - area.x;
                        let ly = y - area.y;
                        events.push(Event::new(EventType::DoubleClick, *id)
                            .with_value(format!("{:.1},{:.1}", lx, ly)));
                    }
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if x >= table.x && x <= table.x + table.width && y >= table.y && y <= table.y + table.height {
                        table.handle_mouse_dbclick(x, y);
                        self.dirty_widgets.insert(*id);
                    }
                    if let Some((row, field, value)) = table.take_last_committed() {
                        events.push(Event::new(EventType::Change, *id)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                    }
                }
                // TabControl: 将双击转发到页内 Table
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if tab.handle_content_dbclick(x, y) {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                }
                // ScrollView: 将双击转发到内容插槽内的可编辑 Table
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.handle_mouse_dbclick(x, y) {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                        for (tid, row, field, value) in scroll.take_inner_table_commits() {
                            events.push(Event::new(EventType::Change, tid)
                                .with_item(row, format!("{}={}", field, value))
                                .with_value(value));
                        }
                    }
                }
            }
        }
        // 单独收集 Tab/Stacked 内 Table 因双击切换导致的上一编辑提交
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock() {
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    for (tid, row, field, value) in tab.take_inner_table_commits() {
                        events.push(Event::new(EventType::Change, tid)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                    }
                }
            }
        }
        events
    }

    /// M34·H2 IME 预编辑门面：焦点在浮层内容子件上时在其作用域内跑。
    pub fn handle_ime_preedit(&mut self, text: Option<String>) {
        if let Some(host) = self.focused_host_id() {
            if self.begin_host_scope(host) {
                self.handle_ime_preedit_inner(text);
                self.end_host_scope();
                return;
            }
        }
        self.handle_ime_preedit_inner(text)
    }

    fn handle_ime_preedit_inner(&mut self, text: Option<String>) {
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_disabled {
                        input.set_ime_preedit(text.clone());
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        textarea.set_ime_preedit(text.clone());
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        rich.set_ime_preedit(text.clone());
                        self.dirty_widgets.insert(*id);
                    }
                }
                // TabControl: 转发 IME 预编辑到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if let Some(ref t) = text {
                        if tab.handle_ime_preedit(t) {
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }
                // ScrollView: 转发 IME 预编辑到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if let Some(ref t) = text {
                        if scroll.handle_ime_preedit(t) {
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }
                // Splitter: S1 转发 IME 预编辑到聚焦的内容子组件
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if let Some(ref t) = text {
                        if splitter.handle_ime_preedit(t) {
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }
                // Dialog / Drawer: IME 预编辑同字符输入——内容子件已在作用域主表里由上方通用链接手，
                // 旧的转发臂会令同一段预编辑写两遍，此处作废。
                // FloatLayout: 转发 IME 预编辑到聚焦的内容子组件，刷新 Overlay 面板
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    if let Some(ref t) = text {
                        if fl.is_visible && fl.handle_ime_preedit(t) {
                            self.pending_overlay_reregister.insert(*id);
                        }
                    }
                }
            }
        }
    }

    /// M34·H2 IME 提交门面：焦点在浮层内容子件上时在其作用域内跑。
    pub fn handle_ime_commit(&mut self, text: &str) -> Vec<Event> {
        if let Some(host) = self.focused_host_id() {
            if self.begin_host_scope(host) {
                let events = self.handle_ime_commit_inner(text);
                self.end_host_scope();
                return events;
            }
        }
        self.handle_ime_commit_inner(text)
    }

    fn handle_ime_commit_inner(&mut self, text: &str) -> Vec<Event> {
        let mut events = Vec::new();

        // 展开的可搜索 Select 优先截获 IME 提交：中文等合成字符不经 KeyPressEvent 的
        // `to_text`，只从这里到达；不在此接住就会「英文能过滤、打中文毫无反应」。
        let filter_targets = self.expanded_filterable_selects();
        let has_filterable_select = !filter_targets.is_empty();
        for (id, widget) in filter_targets {
            let mut typed: Option<(String, bool)> = None;
            if let Ok(mut w) = widget.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    if select.is_expanded && select.is_filterable {
                        let byte_idx = select.filter_text.char_indices()
                            .nth(select.filter_cursor)
                            .map(|(i, _)| i)
                            .unwrap_or(select.filter_text.len());
                        select.filter_text.insert_str(byte_idx, text);
                        select.filter_cursor += text.chars().count();
                        select.update_filtered_indices();
                        typed = Some((select.filter_text.clone(), select.filter_method.is_some()));
                    }
                }
            }
            if let Some((value, has_filter_method)) = typed {
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(value.clone()));
                if has_filter_method {
                    events.push(Event::new(EventType::Filter, id).with_value(value));
                }
            }
        }
        // 过滤结果已改变，立即重注册 Overlay：IME 链路的调用方（各平台 handler）
        // 不会像 KeyPressEvent 那样代跑这一步，否则下拉列表停在旧结果上。
        self.process_overlay_reregister();

        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                // 展开的搜索框正在取字：不再把提交串写进其它输入框
                if has_filterable_select {
                    continue;
                }
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly && !input.is_disabled {
                        input.commit_ime_text(text);
                        self.dirty_widgets.insert(*id);
                        let value = input.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && !textarea.is_readonly {
                        textarea.commit_ime_text(text);
                        self.dirty_widgets.insert(*id);
                        let value = textarea.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused && !rich.is_readonly {
                        rich.commit_ime_text(text);
                        self.dirty_widgets.insert(*id);
                        let value = rich.plain_text();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                }
                // TabControl: 转发 IME 提交到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if tab.handle_ime_commit(text) {
                        self.dirty_widgets.insert(*id);
                        events.push(Event::new(EventType::Input, *id));
                    }
                }
                // ScrollView: 转发 IME 提交到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.handle_ime_commit(text) {
                        self.dirty_widgets.insert(*id);
                        // 收集内部 Input IME 提交冒泡的 @input
                        events.extend(scroll.take_pending_events());
                    }
                }
                // Splitter: S1 转发 IME 提交到聚焦的内容子组件
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.handle_ime_commit(text) {
                        self.dirty_widgets.insert(*id);
                        events.extend(splitter.take_pending_events());
                    }
                }
                // Dialog / Drawer: IME 提交同字符输入——由 M34·H2 作用域内的通用链接手，转发臂作废。
                // FloatLayout: 转发 IME 提交到聚焦的内容子组件，刷新 Overlay 面板
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    if fl.is_visible && fl.handle_ime_commit(text) {
                        events.extend(fl.take_pending_events());
                        self.pending_overlay_reregister.insert(*id);
                    }
                }
                // Table: 编辑模式下的 IME 输入
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_editing() {
                        for c in text.chars() {
                            table.handle_edit_char(c);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
        events
    }

    /// 送达异步剪贴板读取结果（`UiMessage::PasteResult` 回投）：
    /// 遍历顶层组件，把文本交给处于 `paste_pending` 认领态的 TextArea；
    /// ScrollView/TabControl 转发到其内部组件。返回是否有组件认领成功（据此触发重绘）。
    /// M34·H2 粘贴结果门面：异步剪贴板回投时已不在任何派发作用域内，不将子件临时主表化就会
    /// 「抽屉里 Ctrl+V 有按下反应、结果回来却写不进框」。
    pub fn handle_paste_result(&mut self, text: Option<String>) -> bool {
        if let Some(host) = self.focused_host_id() {
            if self.begin_host_scope(host) {
                let applied = self.handle_paste_result_inner(text);
                self.end_host_scope();
                return applied;
            }
        }
        self.handle_paste_result_inner(text)
    }

    fn handle_paste_result_inner(&mut self, text: Option<String>) -> bool {
        let mut applied = false;
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && input.paste_pending {
                        if input.apply_paste_result(text.clone()) {
                            self.dirty_widgets.insert(*id);
                            applied = true;
                        }
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && textarea.paste_pending {
                        if textarea.apply_paste_result(text.clone()) {
                            self.dirty_widgets.insert(*id);
                            applied = true;
                        }
                    }
                }
                // TabControl: 转发粘贴结果到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if tab.handle_paste_result(text.clone()) {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                    }
                }
                // ScrollView: 转发粘贴结果到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.handle_paste_result(text.clone()) {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                    }
                }
                // Splitter: 转发粘贴结果到面板内输入子件
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.handle_paste_result(text.clone()) {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                    }
                }
            }
        }
        applied
    }

    /// 送达异步文件选择结果（`UiMessage::FilePicked` 回投）：
    /// 按 token 匹配处于 `pick_token` 认领态的 Upload 组件（顶层 + ScrollView/TabControl 内部）；
    /// FileDialog 认领成功时额外派发事件（选中→`@confirm`(全部路径 CSV)+`@close`；取消→仅 `@close`）。
    /// 返回 `(是否有组件认领成功, 待派发事件)`。
    pub fn handle_file_picked(&mut self, token: u64, paths: Vec<String>) -> (bool, Vec<Event>) {
        let mut applied = false;
        let mut events = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(upload) = w.as_any_mut().downcast_mut::<crate::component::widget::upload::UploadComponent>() {
                    if upload.pick_token == Some(token) && upload.apply_file_picked(token, paths.clone()) {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                        // 选中回投派发 @change（value=全部选中路径 CSV），与 FileDialog @confirm 对齐。
                        if !paths.is_empty() {
                            events.push(Event::new(EventType::Change, *id).with_value(paths.join(",")));
                        }
                    }
                }
                // TabControl: 转发文件选择结果到内容组件（内容 Upload 认领时回带 @change）
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    let evs = tab.handle_file_picked(token, paths.clone());
                    if !evs.is_empty() {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                        events.extend(evs);
                    }
                }
                // ScrollView: 转发文件选择结果到内容组件（Upload 常嵌于 ScrollView，认领时回带 @change）
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    let evs = scroll.handle_file_picked(token, paths.clone());
                    if !evs.is_empty() {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                        events.extend(evs);
                    }
                }
                // FileDialog: Open 模式原生面板回投认领。选中派发 @confirm(全路径 CSV) + @close；
                // 取消（paths 为空）仅派发 @close（与旧自绘浮层“点任意处取消”语义保持兼容）。
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::file_dialog::FileDialog>() {
                    if dlg.pick_token == Some(token) {
                        dlg.pick_token = None;
                        if !paths.is_empty() {
                            events.push(Event::new(EventType::Confirm, *id).with_value(paths.join(",")));
                        }
                        events.push(Event::new(EventType::Close, *id));
                        self.dirty_widgets.insert(*id);
                        applied = true;
                    }
                }
            }
        }
        (applied, events)
    }

    pub fn get_input_bindings(&self) -> Vec<(String, String)> {
        let mut result = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if let Some(field_name) = self.reverse_bindings.get(id) {
                        result.push((field_name.clone(), input.text.clone()));
                    }
                } else if let Some(textarea) = w
                    .as_any()
                    .downcast_ref::<crate::component::widget::textarea::TextArea>()
                {
                    // TextArea 与 Input 同为文本输入控件，需参与 widget→model 双向回写：
                    // 否则在其内部选中删除/退格/打字后，绑定的 model 字段（如 text: {{content}}）
                    // 不会被同步更新。回写后 sync_bindings_to_view 会 set_field 写回模型。
                    if let Some(field_name) = self.reverse_bindings.get(id) {
                        result.push((field_name.clone(), textarea.text.clone()));
                    }
                }
            }
        }
        // Dialog 内容子组件不进主 widgets，但其 Input/TextArea/CheckBox/Switch 的 {{}} 绑定
        // 同样需 widget→model 回写（否则对话框内表单输入不会同步回模型字段）。
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                    for (cid, cw) in dialog.inner_widget_entries() {
                        let field_name = match self.reverse_bindings.get(&cid) {
                            Some(f) => f.clone(),
                            None => continue,
                        };
                        if let Ok(c) = cw.lock() {
                            if let Some(input) = c.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                                result.push((field_name, input.text.clone()));
                            } else if let Some(ta) = c.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                                result.push((field_name, ta.text.clone()));
                            } else if let Some(cb) = c.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
                                result.push((field_name, if cb.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sw) = c.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
                                result.push((field_name, if sw.checked { "true".to_string() } else { String::new() }));
                            }
                        }
                    }
                }
                // Drawer 内容子组件同样不进主 widgets，其 Input/TextArea/CheckBox/Switch 的 {{}} 绑定需回写模型
                if let Some(drawer) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>() {
                    for (cid, cw) in drawer.inner_widget_entries() {
                        let field_name = match self.reverse_bindings.get(&cid) {
                            Some(f) => f.clone(),
                            None => continue,
                        };
                        if let Ok(c) = cw.lock() {
                            if let Some(input) = c.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                                result.push((field_name, input.text.clone()));
                            } else if let Some(ta) = c.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                                result.push((field_name, ta.text.clone()));
                            } else if let Some(cb) = c.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
                                result.push((field_name, if cb.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sw) = c.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
                                result.push((field_name, if sw.checked { "true".to_string() } else { String::new() }));
                            }
                        }
                    }
                }
                // FloatLayout 内容子组件同样不进主 widgets，其 Input/TextArea/CheckBox/Switch 的 {{}} 绑定需回写模型
                if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                    for (cid, cw) in fl.inner_widget_entries() {
                        let field_name = match self.reverse_bindings.get(&cid) {
                            Some(f) => f.clone(),
                            None => continue,
                        };
                        if let Ok(c) = cw.lock() {
                            if let Some(input) = c.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                                result.push((field_name, input.text.clone()));
                            } else if let Some(ta) = c.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                                result.push((field_name, ta.text.clone()));
                            } else if let Some(cb) = c.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
                                result.push((field_name, if cb.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sw) = c.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
                                result.push((field_name, if sw.checked { "true".to_string() } else { String::new() }));
                            }
                        }
                    }
                }
                // M16·S1：Splitter 面板子件同样不进主 widgets，其文本/勾选类 {{}} 绑定需回写模型
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    for (cid, cw) in splitter.inner_widget_entries() {
                        let field_name = match self.reverse_bindings.get(&cid) {
                            Some(f) => f.clone(),
                            None => continue,
                        };
                        if let Ok(c) = cw.lock() {
                            if let Some(input) = c.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                                result.push((field_name, input.text.clone()));
                            } else if let Some(ta) = c.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                                result.push((field_name, ta.text.clone()));
                            } else if let Some(cb) = c.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
                                result.push((field_name, if cb.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sw) = c.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
                                result.push((field_name, if sw.checked { "true".to_string() } else { String::new() }));
                            }
                        }
                    }
                }
            }
        }
        result
    }

    pub fn set_select_options(&mut self, widget_id: u64, options: Vec<crate::component::widget::select::SelectOption>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    select.set_options(options.clone());
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                    radio.set_options(options.clone());
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    tracing::debug!("set_select_options called for List with {} options", options.len());
                    list.set_item_count(options.len());
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        // 顶层 widgets 中找不到：尝试在容器内部缓存里查找
        //（内部组件不注册到顶层 widgets，与 set_list_data_any 同模式）
        self.set_select_options_inners(widget_id, options)
    }
    
    /// 在**任意容器**的内部子件里设 Select/RadioGroup/List 的 options（M51·H11 统一寻址）。
    ///
    /// 旧实现只认 ScrollView + Dialog/Drawer/FloatLayout/Splitter（**独缺 Tab**），与 List/Tree 那几支
    /// 的容器白名单正好互补不一致 ⇒ 页内 Select 的 `options: {{…}}` 永远进不来。现改走
    /// [`with_inner_widget_mut`](Self::with_inner_widget_mut)，本函数只剩类型筛选。
    fn set_select_options_inners(&mut self, widget_id: u64, options: Vec<crate::component::widget::select::SelectOption>) -> bool {
        self.with_inner_widget_mut(widget_id, |w| {
            if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                select.set_options(options.clone());
                true
            } else if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                radio.set_options(options.clone());
                true
            } else if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                list.set_item_count(options.len());
                true
            } else {
                false
            }
        })
    }

    /// 为 List 组件设置数据，支持 Vec<基础类型/String/impl FieldGettable>
    pub fn set_list_data<T: crate::component::widget::list::ListItemData + 'static>(&mut self, widget_id: u64, items: Vec<T>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    list.set_data(items);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        false
    }

    /// 为 List 组件设置数据（从 View 字段同步，已包装为 ListItemData）
    pub fn set_list_data_any(&mut self, widget_id: u64, items: Vec<Box<dyn crate::component::widget::list::ListItemData>>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    list.set_data_boxed(items);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        // 在 widgets 中找不到，下钻容器内部子件（M51·H11：不再只认 Tab/ScrollView/Splitter 三家，
        // Dialog/Drawer/FloatLayout 与任意层嵌套均可达，advice §17「抽屉里的 List 拿不到行数据」即此缺口）
        self.with_inner_widget_mut(widget_id, |w| {
            if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                list.set_data_boxed(items);
                true
            } else {
                false
            }
        })
    }

    /// 为 Repeater 组件设置数据（从 View 字段同步）。命中目标 widget 是 Repeater 才成功并返回 true。
    ///
    /// 与 List/Tree/Table 互斥：Repeater 在 [`Self::set_list_data_any`] 里 downcast 失败（它不是 List），
    /// 故 [`crate::ui::widget_factory::WidgetFactory::sync_view_data`] 的 any_vec 分支须**先**调用本方法，
    /// 命中即把展开重排记账、不再走 List/Cascader/Tree/Table 分支。
    pub fn set_repeater_data(&mut self, widget_id: u64, items: Vec<Box<dyn crate::component::widget::list::ListItemData>>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(repeater) = w
                    .as_any_mut()
                    .downcast_mut::<crate::component::widget::repeater::Repeater>()
                {
                    repeater.set_items(items);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        // M51·H11：与 List/Tree/Table 同属 `data:` 族，容器内部（抽屉/对话框/Tab 页）同样可达
        self.with_inner_widget_mut(widget_id, move |w| {
            if let Some(repeater) = w
                .as_any_mut()
                .downcast_mut::<crate::component::widget::repeater::Repeater>()
            {
                repeater.set_items(items);
                true
            } else {
                false
            }
        })
    }

    /// 为 Tree 组件设置数据（从 View 字段同步，已包装为 TreeItemData）
    pub fn set_tree_data_any(&mut self, widget_id: u64, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let was_empty = tree.root_count() == 0;
                    tree.set_data_any(items);
                    self.dirty_widgets.insert(widget_id);
                    // Tree 从无数据变为有数据时，需要全量渲染以确保正确显示
                    if was_empty && tree.root_count() > 0 {
                        self.needs_full_render = true;
                    }
                    return true;
                }
            }
        }
        // 在 widgets 中找不到，下钻容器内部子件（M51·H11，与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(widget_id, |w| {
            if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                tree.set_data_any(items);
                true
            } else {
                false
            }
        })
    }

    /// 从 Box<dyn TreeItemData> 列表设置 Tree 数据（推荐，能正确递归构建子树）
    pub fn set_tree_data_from_items(&mut self, widget_id: u64, items: Vec<Box<dyn crate::component::widget::tree::TreeItemData>>) -> bool {
        tracing::debug!("[TREE_DATA] set_tree_data_from_items called: widget_id={}, items_count={}", widget_id, items.len());
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let was_empty = tree.root_count() == 0;
                    tree.set_data_from_items(items);
                    self.dirty_widgets.insert(widget_id);
                    if was_empty && tree.root_count() > 0 {
                        self.needs_full_render = true;
                    }
                    tracing::debug!("[TREE_DATA] Set directly on Tree widget, root_count={}", tree.root_count());
                    return true;
                }
            }
        }
        tracing::debug!("[TREE_DATA] Widget not found in top-level, searching container inner widgets...");
        // 在 widgets 中找不到，下钻容器内部子件（M51·H11，与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(widget_id, |w| {
            if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                tree.set_data_from_items(items);
                tracing::debug!("[TREE_DATA] Set on Tree inside container cache, root_count={}", tree.root_count());
                true
            } else {
                tracing::debug!("[TREE_DATA] widget_id={widget_id} 命中了内部子件但不是 Tree");
                false
            }
        })
    }

    pub fn set_table_data_any(&mut self, id: u64, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        // 先转换为 TableItemData
        let table_items: Vec<Box<dyn crate::component::widget::table::TableItemData>> = items
            .into_iter()
            .map(|item| Box::new(crate::component::widget::table::AnyTableItemData::new(item)) as Box<dyn crate::component::widget::table::TableItemData>)
            .collect();
        self.set_table_data_from_items(id, table_items)
    }

    pub fn set_table_data_from_items(&mut self, id: u64, items: Vec<Box<dyn crate::component::widget::table::TableItemData>>) -> bool {
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    table.set_data_from_items(items);
                    self.dirty_widgets.insert(id);
                    return true;
                }
            }
        }
        // 在 widgets 中找不到，下钻容器内部子件（M51·H11，与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(id, move |w| {
            if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                table.set_data_from_items(items);
                true
            } else {
                false
            }
        })
    }

    /// 把 TreeItemData 节点（含 children 递归）转换为 Cascader 级联节点
    fn cascader_node_from_item(item: &dyn crate::component::widget::tree::TreeItemData) -> crate::component::widget::cascader::CascaderNode {
        crate::component::widget::cascader::CascaderNode {
            label: item.display_value(),
            value: item.key(),
            children: item.children().iter().map(|c| Self::cascader_node_from_item(c.as_ref())).collect(),
        }
    }

    /// 向 Cascader 组件注入级联数据（数据绑定同步用，与 set_tree_data_any 同源）。
    /// 仅当目标 widget 是 Cascader（顶层或**任意容器**的内部子件）时成功。
    pub fn set_cascader_data(&mut self, widget_id: u64, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        let nodes: Vec<crate::component::widget::cascader::CascaderNode> = items.into_iter()
            .map(|item| {
                let wrapped = crate::component::widget::tree::AnyTreeItemData::new(item);
                Self::cascader_node_from_item(&wrapped)
            })
            .collect();
        self.set_cascader_nodes(widget_id, nodes, Vec::new())
    }

    /// 向 Cascader 组件设置级联节点数据与确认选中路径（重建恢复与命令式注入共用）
    pub fn set_cascader_nodes(&mut self, widget_id: u64, nodes: Vec<crate::component::widget::cascader::CascaderNode>, confirmed: Vec<usize>) -> bool {
        if let Some(widget) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                    ca.set_nodes(nodes);
                    if !confirmed.is_empty() {
                        ca.set_confirmed(confirmed);
                    }
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        // 顶层 widgets 找不到：下钻容器内部子件（M51·H11，与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(widget_id, move |w| {
            if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                ca.set_nodes(nodes);
                if !confirmed.is_empty() {
                    ca.set_confirmed(confirmed);
                }
                true
            } else {
                false
            }
        })
    }

    /// 收集所有 Cascader 的级联数据与确认选中路径（顶层与 ScrollView 内部），供 resize 重建后恢复
    pub fn get_all_cascader_data(&self) -> Vec<(u64, Vec<crate::component::widget::cascader::CascaderNode>, Vec<usize>)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(ca) = w.as_any().downcast_ref::<crate::component::widget::cascader::Cascader>() {
                    if !ca.nodes.is_empty() {
                        result.push((*id, ca.nodes.clone(), ca.confirmed.clone()));
                    }
                }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock() {
                            if let Some(ca) = iw.as_any().downcast_ref::<crate::component::widget::cascader::Cascader>() {
                                if !ca.nodes.is_empty() {
                                    result.push((iid, ca.nodes.clone(), ca.confirmed.clone()));
                                }
                            }
                        }
                    }
                }
            }
        }
        result
    }

    /// 把 TreeItemData 节点（含 children 递归）转换为 TreeSelect 树节点
    fn tree_select_node_from_item(item: &dyn crate::component::widget::tree::TreeItemData) -> crate::component::widget::tree_select::TreeSelectNode {
        crate::component::widget::tree_select::TreeSelectNode {
            label: item.display_value(),
            value: item.key(),
            children: item.children().iter().map(|c| Self::tree_select_node_from_item(c.as_ref())).collect(),
        }
    }

    /// 向 TreeSelect 组件注入树数据（数据绑定同步用，与 set_cascader_data 同源）。
    /// 仅当目标 widget 是 TreeSelect（顶层或**任意容器**的内部子件）时成功。
    pub fn set_tree_select_data(&mut self, widget_id: u64, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        let nodes: Vec<crate::component::widget::tree_select::TreeSelectNode> = items.into_iter()
            .map(|item| {
                let wrapped = crate::component::widget::tree::AnyTreeItemData::new(item);
                Self::tree_select_node_from_item(&wrapped)
            })
            .collect();
        self.set_tree_select_nodes(widget_id, nodes, Vec::new())
    }

    /// 向 TreeSelect 组件设置树节点数据与已勾选叶子集合（重建恢复与命令式注入共用）
    pub fn set_tree_select_nodes(&mut self, widget_id: u64, nodes: Vec<crate::component::widget::tree_select::TreeSelectNode>, checked: Vec<String>) -> bool {
        let apply = |ts: &mut crate::component::widget::tree_select::TreeSelect| {
            ts.set_nodes(nodes.clone());
            if !checked.is_empty() {
                ts.set_checked_values(checked.clone());
            }
        };
        if let Some(widget) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                    let was_empty = ts.nodes.is_empty();
                    apply(ts);
                    self.dirty_widgets.insert(widget_id);
                    if was_empty {
                        self.needs_full_render = true;
                    }
                    return true;
                }
            }
        }
        // 顶层 widgets 找不到：下钻容器内部子件（M51·H11，与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(widget_id, move |w| {
            if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                ts.set_nodes(nodes);
                if !checked.is_empty() {
                    ts.set_checked_values(checked);
                }
                true
            } else {
                false
            }
        })
    }

    /// 收集所有 TreeSelect 的树数据与已勾选叶子集合（顶层与 ScrollView 内部），供 resize 重建后恢复
    pub fn get_all_tree_select_data(&self) -> Vec<(u64, Vec<crate::component::widget::tree_select::TreeSelectNode>, Vec<String>)> {
        let mut result = Vec::new();
        let collect = |ts: &crate::component::widget::tree_select::TreeSelect, id: u64, out: &mut Vec<(u64, Vec<crate::component::widget::tree_select::TreeSelectNode>, Vec<String>)>| {
            if !ts.nodes.is_empty() {
                let checked: Vec<String> = ts.value_csv().split(',').map(|s| s.to_string()).filter(|s| !s.is_empty()).collect();
                out.push((id, ts.nodes.clone(), checked));
            }
        };
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(ts) = w.as_any().downcast_ref::<crate::component::widget::tree_select::TreeSelect>() {
                    collect(ts, *id, &mut result);
                }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock() {
                            if let Some(ts) = iw.as_any().downcast_ref::<crate::component::widget::tree_select::TreeSelect>() {
                                collect(ts, iid, &mut result);
                            }
                        }
                    }
                }
            }
        }
        result
    }

    pub fn get_select_selected_index(&self, widget_id: u64) -> Option<usize> {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    return Some(select.selected_index);
                }
            }
        }
        None
    }

    pub fn set_select_selected_index(&mut self, widget_id: u64, index: usize) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    if index < select.options.len() {
                        select.selected_index = index;
                        self.dirty_widgets.insert(widget_id);
                        return true;
                    }
                }
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                    if index < radio.options.len() {
                        radio.selected_index = index;
                        self.dirty_widgets.insert(widget_id);
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 应用某 Select 的多选选中索引集合（重建恢复用）。
    pub fn set_select_selected_indices(&mut self, widget_id: u64, indices: Vec<usize>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    if select.is_multiple {
                        select.set_selected_indices(indices);
                        self.dirty_widgets.insert(widget_id);
                        return true;
                    }
                }
            }
        }
        // 顶层 widgets 找不到：下钻 ScrollView 内部缓存（内部 Select 不注册到顶层）
        for (_, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    if let Some(inner_widget) = scroll.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock() {
                            if let Some(select) = inner_w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                                if select.is_multiple {
                                    select.set_selected_indices(indices);
                                    self.needs_full_render = true;
                                    return true;
                                }
                            }
                        }
                        return false;
                    }
                }
            }
        }
        false
    }

    /// 收集所有多选 Select 当前选中的原始索引集合（顶层与 ScrollView 内部），供重建后恢复。
    pub fn get_all_select_multi_states(&self) -> Vec<(u64, Vec<usize>)> {
        let mut out = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if select.is_multiple && !select.selected_set.is_empty() {
                        out.push((*id, select.selected_set.clone()));
                    }
                }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock() {
                            if let Some(select) = iw.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                                if select.is_multiple && !select.selected_set.is_empty() {
                                    out.push((iid, select.selected_set.clone()));
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    pub fn get_all_select_states(&self) -> Vec<(u64, usize)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    result.push((*id, select.selected_index));
                }
                if let Some(radio) = w.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>() {
                    result.push((*id, radio.selected_index));
                }
                // ScrollView 内部的 Select/RadioGroup 不在顶层 widgets 中，需一并收集，
                // 否则重建（resize/reload）后其选中状态会丢失。
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock() {
                            if let Some(select) = iw.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                                result.push((iid, select.selected_index));
                            }
                            if let Some(radio) = iw.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>() {
                                result.push((iid, radio.selected_index));
                            }
                        }
                    }
                }
            }
        }
        result
    }

    pub fn get_all_select_options(&self) -> Vec<(u64, Vec<crate::component::widget::select::SelectOption>)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if !select.options.is_empty() {
                        result.push((*id, select.options.clone()));
                    }
                }
                if let Some(radio) = w.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>() {
                    if !radio.options.is_empty() {
                        result.push((*id, radio.options.clone()));
                    }
                }
                // ScrollView 内部的 Select/RadioGroup 不在顶层 widgets 中，需一并收集选项，
                // 否则重建（resize/reload）后内部 Select 的 {{options}} 绑定会丢失（下拉为空）。
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock() {
                            if let Some(select) = iw.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                                if !select.options.is_empty() {
                                    result.push((iid, select.options.clone()));
                                }
                            }
                            if let Some(radio) = iw.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>() {
                                if !radio.options.is_empty() {
                                    result.push((iid, radio.options.clone()));
                                }
                            }
                        }
                    }
                }
            }
        }
        result
    }

    // ===== M41·R1 运行期态自述回注（取代逐组件手写快照对）=====

    /// 采集**全部**组件自述的运行期态（整树重建前调用）。
    ///
    /// 与旧的 `get_all_select_states` / `get_all_splitter_ratios` 那类手写采集的区别：本函数沿
    /// [`Widget::child_widget_entries`] 这一条通用递归下钻，**没有容器类型白名单**——新容器只覆写
    /// 钩子就自动被覆盖，不会再出现「只扫顶层 ⇒ 嵌在 Splitter 面板里的 Tab 选中页必丢」这类
    /// 覆盖面漂移。`bound_attrs` 按 widget id 交出该件声明了 `{{}}` 的属性名，供组件判断某态
    /// 是否已归模型所有（详见 [`Widget::runtime_state_snapshot`]）。
    pub fn collect_runtime_states(&self, bound_attrs: &HashMap<u64, Vec<String>>) -> Vec<(u64, RuntimeState)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::walk_runtime_states(&**w, *id, bound_attrs, &mut result);
            }
        }
        result
    }

    /// 单子件递归：先收本件自述态，再下钻其内部子件（深度优先，顺序无意义）。
    fn walk_runtime_states(
        widget: &dyn Widget,
        id: u64,
        bound_attrs: &HashMap<u64, Vec<String>>,
        out: &mut Vec<(u64, RuntimeState)>,
    ) {
        let empty: Vec<String> = Vec::new();
        if let Some(state) = widget.runtime_state_snapshot(bound_attrs.get(&id).unwrap_or(&empty)) {
            out.push((id, state));
        }
        for (cid, cwp) in widget.child_widget_entries() {
            if let Ok(cw) = cwp.lock() {
                Self::walk_runtime_states(&**cw, cid, bound_attrs, out);
            }
        }
    }

    /// 整树重建后回注运行期态（须在数据重同步与 `{{}}` 绑定重放**之后**调用，否则会被
    /// 后到的绑定盖掉）。按 id 定位：顶层命中即取，未命中沿与抓取时**同一条**递归
    /// （[`find_widget_deep`](Self::find_widget_deep)）下钻，杜绝「抓得到、放不回去」。
    /// 件在新树里不存在（该处被删 / 换成了别的 tag）则静默丢弃该载荷。
    pub fn apply_runtime_states(&mut self, entries: Vec<(u64, RuntimeState)>) {
        for (widget_id, state) in entries {
            let ptr = match self.widgets.get(&widget_id) {
                Some(p) => p.clone(),
                None => match self.find_widget_deep(widget_id) {
                    Some(p) => p,
                    None => continue,
                },
            };
            if let Ok(mut w) = ptr.lock() {
                w.restore_runtime_state(state);
                // 回注可能改变外观（折叠箭头 / 选中高亮 / 光标），标脏让增量路径也重绘。
                self.dirty_widgets.insert(widget_id);
            }
        }
    }

    /// 按 id 沿 [`Widget::child_widget_entries`] 递归取内部子件（迭代 + 栈，避免深层嵌套递归过深）。
    /// 与 [`collect_runtime_states`](Self::collect_runtime_states) 共用同一条递归口径是刻意为之：
    /// 只要容器覆写了钩子，抓取与回注就必然同时覆盖到它的子件。
    fn find_widget_deep(&self, widget_id: u64) -> Option<WidgetPtr> {
        let mut stack: Vec<WidgetPtr> = self.widgets.values().cloned().collect();
        while let Some(ptr) = stack.pop() {
            let Ok(w) = ptr.lock() else { continue };
            for (cid, cwp) in w.child_widget_entries() {
                if cid == widget_id {
                    return Some(cwp);
                }
                stack.push(cwp);
            }
        }
        None
    }

    /// M51·H11（advice §17）：**容器内部子件**按数值 id 定位的唯一入口（数据/选项回灌共用）。
    ///
    /// 两趟：
    /// 1. 逐个顶层宿主问 [`Widget::inner_widget_by_numeric_id`]（保留各宿主自己的命中优先级，如 Tab
    ///    的「当前可见页优先」）；
    /// 2. 未命中再沿 [`Widget::child_widget_entries`] 全递归（[`find_widget_deep`](Self::find_widget_deep)）
    ///    兜底，覆盖「Dialog 里再套 ScrollView/Splitter」这类宿主自持子件的宿主。
    ///
    /// 存在的理由：`data:` / `options:` / `model:` 的回灌此前在**每个** setter 里手写一份 downcast
    /// 容器白名单，且各处清单不一致——List/Tree/Table/Cascader/TreeSelect 五支只认
    /// Tab/ScrollView/Splitter（**穿不进 Dialog/Drawer/FloatLayout**），Select options 一支反而只认
    /// 浮层（**穿不进 Tab**）。同一子件上「标量 `{{}}` 生效、集合绑定静默失效」即此成因（标量走
    /// `set_widget_attr`，那条早已按宿主 `set_inner_widget_attr` 穿透）。改为一条通用寻址后，
    /// **新增容器只要覆写 `child_widget_entries` 就自动被回灌覆盖**，与 M41·R1 运行期态递归同哲学。
    fn locate_inner_widget(&self, widget_id: u64) -> Option<WidgetPtr> {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(found) = w.inner_widget_by_numeric_id(widget_id) {
                    return Some(found);
                }
            }
        }
        self.find_widget_deep(widget_id)
    }

    /// M51·H11：对「不进主注册表的容器内部子件」执行一次可变操作（数据/选项回灌共用出口）。
    ///
    /// 闭包返回 `true` = 已应用到目标件；命中即置 `needs_full_render`：内部子件不在脏区体系内，
    /// 只标 `dirty_widgets` 增量路径画不出来（与被取代的各容器手写分支同口径）。
    /// 顶层 `widgets` 的快路径仍由各调用方先走（那条走脏区，无需整帧重绘）。类型不符（同 id 但
    /// 不是该组件）返回 `false`，与旧白名单分支一致。锁被占/件不存在同样返回 `false`。
    fn with_inner_widget_mut(
        &mut self,
        widget_id: u64,
        apply: impl FnOnce(&mut dyn Widget) -> bool,
    ) -> bool {
        let Some(ptr) = self.locate_inner_widget(widget_id) else {
            return false;
        };
        let Ok(mut w) = ptr.lock() else { return false };
        // 两层解引用：先卸 `MutexGuard`、再卸 `Box`（`&mut *w` 只会停在 `&mut Box<dyn Widget>`）
        let inner: &mut dyn Widget = &mut **w;
        if apply(inner) {
            self.needs_full_render = true;
            return true;
        }
        false
    }

    /// 收集各「数据驱动」TabControl 的动态页数据（仅经 `set_pages_from_data` 注入过的页），
    /// 连同其当前选中索引，供整树重建后回注。静态 DSL 页随树自然重建（`data_pages_snapshot()`
    /// 返回 None）故被过滤，绝不干预——避免把内联内容页误擦为仅标题页。
    /// M21·E6：递归下钻 Splitter/ScrollView 面板——设计器编辑区 `editor_tabs` 嵌在 Splitter 里、
    /// 不在顶层 `widgets`，只扫顶层会让重建后新实例零页（render 早退，编辑区整块黑）。
    pub fn get_all_data_tab_pages(&self) -> Vec<(u64, Vec<crate::component::widget::tab::TabDynamicPage>, usize, crate::component::widget::tab::TabSplitState)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::collect_data_tab_pages(&**w, *id, &mut result);
            }
        }
        result
    }

    /// 单组件动态页收集（命中数据驱动 Tab 即记；并递归下钻 Splitter/ScrollView/Tab 页内子件，
    /// 与 `collect_splitter_ratios` 同口径）。
    fn collect_data_tab_pages(widget: &dyn Widget, id: u64, out: &mut Vec<(u64, Vec<crate::component::widget::tab::TabDynamicPage>, usize, crate::component::widget::tab::TabSplitState)>) {
        if let Some(tab) = widget.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
            if let Some((pages, selected, split)) = tab.data_pages_snapshot() {
                out.push((id, pages, selected, split));
            }
            for (iid, iwp) in tab.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_data_tab_pages(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(splitter) = widget.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
            for (iid, iwp) in splitter.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_data_tab_pages(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(scroll) = widget.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
            for (iid, iwp) in scroll.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_data_tab_pages(&**iw, iid, out);
                }
            }
        }
    }

    /// 重建后回注各数据驱动 TabControl 的动态页并恢复选中索引。须在数据回填完成后再走
    /// 选中索引类回注（含 M41·R1 的运行期态递归），使索引钳制到有效页范围内。
    /// M21·E6：顶层未命中经 `find_nested_widget` 下钻 Splitter/ScrollView/Tab 面板子件回注。
    pub fn restore_data_tab_pages(&mut self, entries: &[(u64, Vec<crate::component::widget::tab::TabDynamicPage>, usize, crate::component::widget::tab::TabSplitState)]) {
        for (widget_id, pages, selected, split) in entries {
            if let Some(widget_ptr) = self.widgets.get(widget_id) {
                if let Ok(mut w) = widget_ptr.lock() {
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        tab.restore_data_pages(pages.clone(), *selected, split.clone());
                        continue;
                    }
                }
            }
            if let Some(inner) = self.find_nested_widget(*widget_id) {
                if let Ok(mut w) = inner.lock() {
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        tab.restore_data_pages(pages.clone(), *selected, split.clone());
                    }
                }
            }
        }
    }

    /// 采集各可滚组件的 `(组件 id, 纵向偏移, 横向偏移)`。
    ///
    /// 横向一并采集：resize/reload 走 clear + 整树重建，只存纵向会让 Table 横向滚动条、
    /// ScrollView 叠加横条、Tab 标签条横向位置在窗口变化后全部弹回最左。
    pub fn get_all_scroll_offsets(&self) -> Vec<(u64, f32, f32)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::collect_scroll_offsets(&**w, *id, &mut result);
            }
        }
        result
    }

    /// 单组件滚动偏移收集（递归下钻 ScrollView 内部）
    fn collect_scroll_offsets(widget: &dyn Widget, id: u64, out: &mut Vec<(u64, f32, f32)>) {
        if let Some(scroll) = widget.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
            if scroll.scroll_offset > 0.0 || scroll.scroll_offset_x > 0.0 {
                out.push((id, scroll.scroll_offset, scroll.scroll_offset_x));
            }
            for (iid, iwp) in scroll.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_scroll_offsets(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(tab) = widget.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
            if tab.scroll_offset > 0.0 || tab.strip_scroll > 0.0 {
                out.push((id, tab.scroll_offset, tab.strip_scroll));
            }
            for (iid, iwp) in tab.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_scroll_offsets(&**iw, iid, out);
                }
            }
            return;
        }
        // M16·S6：Splitter 自身无滚动，但面板子件会有（ScrollView/List/Tree/Table），
        // 且它们不在主注册表里——不逐面板下钻，resize 重建后这些子件的滚动位置全部弹回起点。
        if let Some(splitter) = widget.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
            for (iid, iwp) in splitter.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_scroll_offsets(&**iw, iid, out);
                }
            }
            return;
        }
        // (纵向, 横向)：List/Tree 无横向溢出能力，第二项恒为 0
        let (offset, offset_x) = if let Some(list) = widget.as_any().downcast_ref::<crate::component::widget::list::List>() {
            (list.scroll_offset, 0.0)
        } else if let Some(tree) = widget.as_any().downcast_ref::<crate::component::widget::tree::Tree>() {
            (tree.scroll_offset, 0.0)
        } else if let Some(table) = widget.as_any().downcast_ref::<crate::component::widget::table::Table>() {
            (table.scroll_offset_y, table.scroll_offset_x)
        } else if let Some(code) = widget.as_any().downcast_ref::<crate::component::widget::code::Code>() {
            // M21·E5：整树重建（resize/reload）后保住编辑器纵向滚动位置（Code 无横向溢出滚动条语义）。
            (code.scroll_y, 0.0)
        } else {
            (0.0, 0.0)
        };
        if offset > 0.0 || offset_x > 0.0 {
            out.push((id, offset, offset_x));
        }
    }

    /// 重建后恢复各组件的滚动偏移（纵/横两轴）。
    ///
    /// 必须在 List/Tree/Table 的数据恢复之后调用：这些组件的可滚范围由条目数与行高
    /// 算出，若条目尚未回填则 max=0，钳制会把旧偏移直接压成 0（等于没恢复）。
    pub fn restore_scroll_offsets(&mut self, offsets: &[(u64, f32, f32)]) {
        for (widget_id, offset, offset_x) in offsets {
            if *offset <= 0.0 && *offset_x <= 0.0 {
                continue;
            }
            self.apply_scroll_offset_by_id(*widget_id, *offset, *offset_x);
        }
    }

    /// M16·S1/S2：重建前快照各 Splitter 的运行期分隔边界（全部分隔条）。
    /// 整树重建后新实例复位为 DSL 声明值，拖定比例不回注则最大化/resize 后面板比例丢失。
    /// `boundaries` 为各条中心比例（长度 = 分隔条数）。
    ///
    /// M16·S6：递归下钻——S4 起面板内可再嵌 Splitter（内层件不在顶层 `widgets` 里），
    /// 只扫顶层则嵌套件的比例在 resize 后丢失；ScrollView/Tab 内的 Splitter 同此一并覆盖。
    pub fn get_all_splitter_ratios(&self) -> Vec<(u64, Vec<f32>)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::collect_splitter_ratios(&**w, *id, &mut result);
            }
        }
        result
    }

    /// 单组件分隔边界收集（递归下钻 Splitter / ScrollView / TabControl 的内部子件）
    fn collect_splitter_ratios(widget: &dyn Widget, id: u64, out: &mut Vec<(u64, Vec<f32>)>) {
        if let Some(sp) = widget.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
            out.push((id, sp.boundaries.clone()));
            for (iid, iwp) in sp.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_splitter_ratios(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(scroll) = widget.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
            for (iid, iwp) in scroll.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_splitter_ratios(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(tab) = widget.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
            for (iid, iwp) in tab.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_splitter_ratios(&**iw, iid, out);
                }
            }
        }
    }

    /// M16·S1/S2：重建后回注 Splitter 分隔边界。set_boundaries 逐条夹取并 relayout
    /// 面板子件；无变化则不标脏。
    pub fn restore_splitter_ratio(&mut self, widget_id: u64, boundaries: &[f32]) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(sp) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    let changed = sp.boundaries.len() == boundaries.len()
                        && sp.boundaries.iter().zip(boundaries).any(|(a, b)| (a - b).abs() > 1e-4);
                    if changed {
                        sp.set_boundaries(boundaries);
                        self.dirty_widgets.insert(widget_id);
                    }
                    return true;
                }
            }
        }
        // M16·S6：嵌套 Splitter 不在顶层 widgets 里，需经宿主容器下钻寻址
        //（内部子件不在脏区体系内，改比例后要整帧重绘才能体现新分隔）
        if let Some(inner_widget) = self.find_nested_widget(widget_id) {
            if let Ok(mut iw) = inner_widget.lock() {
                if let Some(sp) = iw.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    let changed = sp.boundaries.len() == boundaries.len()
                        && sp.boundaries.iter().zip(boundaries).any(|(a, b)| (a - b).abs() > 1e-4);
                    if changed {
                        sp.set_boundaries(boundaries);
                        self.needs_full_render = true;
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 在「容器内部子件」中按 id 查 widget：顶层 `widgets` 未命中时，依次下钻
    /// ScrollView / TabControl / Splitter（三者都持有不进主注册表的内部子件）。
    /// 供重建态回注家族（滚动偏移 / Tree 展开态 / 分隔边界）共用。
    fn find_nested_widget(&self, widget_id: u64) -> Option<WidgetPtr> {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock() {
                let found = if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.find_widget_by_id(widget_id)
                } else if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    tab.find_widget_by_id(widget_id)
                } else if let Some(sp) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    sp.find_widget_by_id(widget_id)
                } else {
                    None
                };
                if found.is_some() {
                    return found;
                }
            }
        }
        None
    }

    /// 按 id 写入滚动偏移：先查顶层 widgets，未命中再下钻 ScrollView 内部缓存
    /// （与 set_select_options 同模式）
    fn apply_scroll_offset_by_id(&mut self, widget_id: u64, offset: f32, offset_x: f32) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if Self::apply_scroll_offset(&mut **w, offset, offset_x) {
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        for (_, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    if let Some(inner_widget) = scroll.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock() {
                            if Self::apply_scroll_offset(&mut **inner_w, offset, offset_x) {
                                // 内部子组件不在脏区体系内，需整帧重绘才能体现偏移
                                self.needs_full_render = true;
                                return true;
                            }
                        }
                        return false;
                    }
                }
            }
        }
        // 再下钻 TabControl 各页缓存组件（同样不在脏区体系内，需整帧重绘）
        for (_, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    if let Some(inner_widget) = tab.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock() {
                            if Self::apply_scroll_offset(&mut **inner_w, offset, offset_x) {
                                self.needs_full_render = true;
                                return true;
                            }
                        }
                        return false;
                    }
                }
            }
        }
        // M16·S6：最后下钻 Splitter 面板子件（`find_widget_by_id` 已递归，嵌套面板一并覆盖）
        for (_, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    if let Some(inner_widget) = splitter.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock() {
                            if Self::apply_scroll_offset(&mut **inner_w, offset, offset_x) {
                                self.needs_full_render = true;
                                return true;
                            }
                        }
                        return false;
                    }
                }
            }
        }
        false
    }

    /// 按组件类型写回滚动偏移，各组件内部自行按新的可滚范围钳制。
    /// 横向偏移仅对有横滚能力的组件生效（ScrollView / Tab 标签条 / Table）。
    fn apply_scroll_offset(widget: &mut dyn Widget, offset: f32, offset_x: f32) -> bool {
        if let Some(scroll) = widget.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
            scroll.restore_scroll_offset(offset);
            scroll.restore_scroll_offset_x(offset_x);
            return true;
        }
        if let Some(tab) = widget.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
            // 逐轴守卫：仅有横向偏移时不能把 scroll_offset 写 0（会抹掉纵向位置）
            if offset > 0.0 {
                tab.scroll_offset = offset;
            }
            tab.restore_strip_scroll(offset_x);
            return true;
        }
        if let Some(list) = widget.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
            list.restore_scroll_offset(offset);
            return true;
        }
        if let Some(tree) = widget.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
            tree.restore_scroll_offset(offset);
            return true;
        }
        if let Some(table) = widget.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
            table.restore_scroll_offset(offset);
            table.restore_scroll_offset_x(offset_x);
            return true;
        }
        if let Some(code) = widget.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
            // M21·E5：回注纵向滚动（Code 内部按 max_scroll 夹取）。
            code.restore_scroll_offset(offset);
            return true;
        }
        false
    }

    /// 收集所有 Tree 的展开节点路径与选中路径（顶层 + ScrollView/TabControl 内部缓存），
    /// 供整树重建后恢复。窗口最大化/还原会 `clear()` 重建，新 Tree 实例默认全部折叠且无选中，
    /// 故必须在重建前抓取展开/选中态。枚举范围与恢复一致，都需下钻容器内部（同 scroll offsets）。
    pub fn get_all_tree_states(&self) -> Vec<(u64, Vec<Vec<usize>>, Option<Vec<usize>>)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::collect_tree_states(&**w, *id, &mut result);
            }
        }
        result
    }

    /// 单组件 Tree 状态收集（递归下钻 ScrollView/TabControl/Splitter 内部）
    fn collect_tree_states(widget: &dyn Widget, id: u64, out: &mut Vec<(u64, Vec<Vec<usize>>, Option<Vec<usize>>)>) {
        if let Some(tree) = widget.as_any().downcast_ref::<crate::component::widget::tree::Tree>() {
            out.push((id, tree.collect_expanded_paths(), tree.get_selected_path().map(|p| p.to_vec())));
            return;
        }
        if let Some(scroll) = widget.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
            for (iid, iwp) in scroll.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_tree_states(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(tab) = widget.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
            for (iid, iwp) in tab.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_tree_states(&**iw, iid, out);
                }
            }
            return;
        }
        // M16·S6：Splitter 面板子件（含嵌套 Splitter）同样按 id 快照 Tree 展开/选中态
        if let Some(splitter) = widget.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
            for (iid, iwp) in splitter.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_tree_states(&**iw, iid, out);
                }
            }
        }
    }

    /// 整树重建（且 Tree 数据已回填）后恢复各 Tree 的展开与选中状态。
    /// 必须在 set_tree_data_* 之后调用：数据尚未回填时路径无节点可展开/选中。
    pub fn restore_tree_states(&mut self, snapshots: &[(u64, Vec<Vec<usize>>, Option<Vec<usize>>)]) {
        for (widget_id, expanded, selected) in snapshots {
            if expanded.is_empty() && selected.is_none() {
                continue;
            }
            self.apply_tree_state_by_id(*widget_id, expanded, selected);
        }
    }

    /// 按 id 写回 Tree 展开/选中态：先查顶层 widgets，未命中再经 `find_nested_widget`
    /// 下钻 ScrollView/TabControl/Splitter 内部缓存。
    fn apply_tree_state_by_id(&mut self, widget_id: u64, expanded: &[Vec<usize>], selected: &Option<Vec<usize>>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    tree.restore_expanded_paths(expanded);
                    tree.restore_selected_path(selected);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        if let Some(inner_widget) = self.find_nested_widget(widget_id) {
            if let Ok(mut iw) = inner_widget.lock() {
                if let Some(tree) = iw.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    tree.restore_expanded_paths(expanded);
                    tree.restore_selected_path(selected);
                    // 内部子组件不在脏区体系内，需整帧重绘才能体现展开/选中变化
                    self.needs_full_render = true;
                    return true;
                }
            }
        }
        false
    }

    pub fn get_widget_id_by_binding(&self, field_name: &str) -> Option<u64> {
        self.reverse_bindings.iter()
            .find(|(_, name)| *name == field_name)
            .map(|(id, _)| *id)
    }

    /// 查找第一个 Popup 类型的 widget id
    pub fn find_popup_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::popup::Popup>().is_some() {
                    return Some(*id);
                }
            }
        }
        None
    }

    /// 按 name 查找 Popup 的 widget id（上下文菜单需定位到指定命名的 Popup）
    pub fn find_popup_id_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(p) = w.as_any().downcast_ref::<crate::component::widget::popup::Popup>() {
                    if p.name == name {
                        return Some(*id);
                    }
                }
            }
        }
        None
    }

    /// 查找第一个 Dialog 类型的 widget id
    pub fn find_dialog_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>().is_some() {
                    return Some(*id);
                }
            }
        }
        None
    }

    /// 按 name 查找 Dialog 的 widget id（供按名显隐门面使用，镜像 find_speed_dial_by_name）
    pub fn find_dialog_id_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                    if dialog.name == name {
                        return Some(*id);
                    }
                }
            }
        }
        None
    }

    /// 查找第一个 Drawer 类型的 widget id
    pub fn find_drawer_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>().is_some() {
                    return Some(*id);
                }
            }
        }
        None
    }

    pub fn find_canvas_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>().is_some() {
                    return Some(*id);
                }
            }
        }
        None
    }

    /// 收集主注册表中**全部** Canvas 的 id（多画布场景需逐个绘制）
    pub fn find_all_canvas_ids(&self) -> Vec<u64> {
        let mut ids = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>().is_some() {
                    ids.push(*id);
                }
            }
        }
        ids
    }

    /// 收集主注册表中**全部** Html 组件的 webview 叠加参数。
    ///
    /// 每项为 `(handle, content, x, y, w, h, visible, new_window, hosts)`：`x/y/w/h` 为窗口客户区**逻辑像素**
    /// （顶层 widget 的 layout 已解析为绝对坐标），交由平台侧按 scale_factor 换算物理像素。
    /// 供 [`crate::ui::widget_factory::WidgetFactory::sync_html_for_view`] 在建树/resize/
    /// 局部刷新后逐个幂等 upsert。
    /// M7 #14：同时穿透 ScrollView 内层 Html，把内容坐标折算为屏幕坐标并裁剪可见性。
    #[allow(clippy::type_complexity)]
    pub fn collect_html_ops(&self) -> Vec<(String, crate::platform::HtmlContent, f32, f32, f32, f32, bool, String, String)> {
        let mut out = Vec::new();
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(html) = w.as_any().downcast_ref::<crate::component::widget::html::Html>() {
                    let (x, y) = html.get_position();
                    let (width, height) = html.get_size();
                    out.push((
                        html.handle.clone(),
                        html.content(),
                        x,
                        y,
                        width,
                        height,
                        html.visible,
                        html.new_window.clone(),
                        html.hosts.clone(),
                    ));
                }
                // ScrollView 内层 Html：跟随滚动平移（M7 #14）。
                // 内容空间 y 减去 scroll_offset 得屏幕 y；超出 ScrollView 视口则隐藏。
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    let offset = scroll.scroll_offset;
                    let offset_x = scroll.scroll_offset_x;
                    let vp_top = scroll.y;
                    let vp_bottom = scroll.y + scroll.height;
                    for (_, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock() {
                            if let Some(html) = iw.as_any().downcast_ref::<crate::component::widget::html::Html>() {
                                let (cx, cy) = (html.x, html.y);
                                let (w, h) = (html.width, html.height);
                                let screen_x = cx - offset_x;
                                let screen_y = cy - offset;
                                // 与视口有交集才可见（webview 不支持裁剪，完全离屏时隐藏）
                                let in_viewport = screen_y + h > vp_top && screen_y < vp_bottom;
                                out.push((
                                    html.handle.clone(),
                                    html.content(),
                                    screen_x,
                                    screen_y,
                                    w,
                                    h,
                                    html.visible && in_viewport,
                                    html.new_window.clone(),
                                    html.hosts.clone(),
                                ));
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// 按字符串句柄（= Html 组件的 DSL `id`）查找其在主注册表中的数字 widget id。
    ///
    /// 供原生侧回投的 Html 事件（`@load`/`@message` 等）经 `handle` 定位到具体组件，
    /// 再组装 `Event{widget_id}` 走 `WidgetFactory::dispatch_event` 路由。穿透 ScrollView 内层。
    pub fn find_html_widget_id_by_handle(&self, handle: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(html) = w.as_any().downcast_ref::<crate::component::widget::html::Html>() {
                    if html.handle == handle {
                        return Some(*id);
                    }
                }
                // 穿透 ScrollView 内层查找（M7 #14）
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (tid, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock() {
                            if let Some(html) = iw.as_any().downcast_ref::<crate::component::widget::html::Html>() {
                                if html.handle == handle {
                                    return Some(tid);
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// 更新指定 ScrollView 内所有 Html 叠加层的屏幕位置与可见性（M7 #14 滚动跟随）。
    ///
    /// 在 `handle_mouse_wheel` / `handle_mouse_drag` 中 ScrollView 滚动偏移变化后调用。
    /// 调用方须持有该 ScrollView widget 的锁（故参数为 `&ScrollView`）；平台函数是全局无锁调用，
    /// 不会与 widget 锁构成死锁。仅当 `webview_available()` 且 window_id 可得时执行。
    pub fn update_html_overlay_for_scroll(scroll: &crate::component::widget::scrollview::ScrollView) {
        if !crate::platform::webview_available() {
            return;
        }
        let Some(window_id) = crate::app::app::Application::get_current_window_id() else {
            return;
        };
        let offset = scroll.scroll_offset;
        let offset_x = scroll.scroll_offset_x;
        let vp_top = scroll.y;
        let vp_bottom = scroll.y + scroll.height;
        for (_, inner) in scroll.inner_widget_entries() {
            if let Ok(iw) = inner.lock() {
                if let Some(html) = iw.as_any().downcast_ref::<crate::component::widget::html::Html>() {
                    let screen_x = html.x - offset_x;
                    let screen_y = html.y - offset;
                    let in_viewport = screen_y + html.height > vp_top && screen_y < vp_bottom;
                    crate::platform::html_set_bounds(&html.handle, window_id, screen_x, screen_y, html.width, html.height);
                    crate::platform::html_set_visible(&html.handle, window_id, html.visible && in_viewport);
                }
            }
        }
    }

    /// 收集主注册表中**全部**已设 src 的 Video 组件的原生 `<video>` 叠加参数（仅 Web 使用）。
    ///
    /// 每项为 `(handle, src_path, x, y, w, h, autoplay, loop, volume)`：`x/y/w/h` 为窗口客户区
    /// 逻辑像素（顶层 widget 的 layout 已解析为绝对坐标），交由平台侧换算物理像素。
    /// 穿透 ScrollView 内层 Video，把内容坐标折算为屏幕坐标并裁剪可见性（同 Html）。
    #[allow(clippy::type_complexity)]
    pub fn collect_video_ops(&self) -> Vec<(String, String, f32, f32, f32, f32, bool, bool, f32, bool)> {
        let mut out = Vec::new();
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(video) = w.as_any().downcast_ref::<crate::component::widget::video::Video>() {
                    if let Some(src) = &video.src {
                        let (x, y) = video.get_position();
                        let (width, height) = video.get_size();
                        out.push((
                            video.handle.clone(),
                            src.clone(),
                            x, y, width, height,
                            video.autoplay, video.loop_play, video.volume,
                            true,
                        ));
                    }
                }
                // ScrollView 内层 Video：跟随滚动平移。
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    let offset = scroll.scroll_offset;
                    let offset_x = scroll.scroll_offset_x;
                    let vp_top = scroll.y;
                    let vp_bottom = scroll.y + scroll.height;
                    for (_, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock() {
                            if let Some(video) = iw.as_any().downcast_ref::<crate::component::widget::video::Video>() {
                                if let Some(src) = &video.src {
                                    let screen_x = video.x - offset_x;
                                    let screen_y = video.y - offset;
                                    let in_viewport = screen_y + video.height > vp_top && screen_y < vp_bottom;
                                    out.push((
                                        video.handle.clone(),
                                        src.clone(),
                                        screen_x, screen_y, video.width, video.height,
                                        video.autoplay, video.loop_play, video.volume,
                                        in_viewport,
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// 按字符串句柄（= Video 组件的 DSL `id`）查找其在主注册表中的数字 widget id（穿透 ScrollView 内层）。
    pub fn find_video_widget_id_by_handle(&self, handle: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(video) = w.as_any().downcast_ref::<crate::component::widget::video::Video>() {
                    if video.handle == handle {
                        return Some(*id);
                    }
                }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (tid, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock() {
                            if let Some(video) = iw.as_any().downcast_ref::<crate::component::widget::video::Video>() {
                                if video.handle == handle {
                                    return Some(tid);
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// 更新指定 ScrollView 内所有 Video 叠加层的屏幕位置与可见性（滚动跟随）。
    ///
    /// 在 `handle_mouse_wheel` / `handle_mouse_drag` 中 ScrollView 滚动偏移变化后调用。
    /// 调用方须持有该 ScrollView widget 的锁（故参数为 `&ScrollView`）；平台函数为全局无锁调用。
    /// 仅当 `video_available()` 且 window_id 可得时执行。
    pub fn update_video_overlay_for_scroll(scroll: &crate::component::widget::scrollview::ScrollView) {
        if !crate::platform::video_available() {
            return;
        }
        let Some(window_id) = crate::app::app::Application::get_current_window_id() else {
            return;
        };
        let offset = scroll.scroll_offset;
        let offset_x = scroll.scroll_offset_x;
        let vp_top = scroll.y;
        let vp_bottom = scroll.y + scroll.height;
        for (_, inner) in scroll.inner_widget_entries() {
            if let Ok(iw) = inner.lock() {
                if let Some(video) = iw.as_any().downcast_ref::<crate::component::widget::video::Video>() {
                    if video.src.is_none() {
                        continue;
                    }
                    let screen_x = video.x - offset_x;
                    let screen_y = video.y - offset;
                    let in_viewport = screen_y + video.height > vp_top && screen_y < vp_bottom;
                    crate::platform::video_set_bounds(&video.handle, window_id, screen_x, screen_y, video.width, video.height);
                    crate::platform::video_set_visible(&video.handle, window_id, in_viewport);
                }
            }
        }
    }

    /// 在 ScrollView 等组件的内部缓存 widget 中查找**全部** Canvas 并逐个执行绘制操作。
    /// 用于 update_region 片段创建的多个 Canvas——它们位于插槽 ScrollView 内部缓存，不进主注册表；
    /// 先收集后锁外回调（避免同时持有多把 widget 锁），绘制后标脏各自宿主 ScrollView。
    /// 返回命中并绘制的 Canvas 数量。
    pub fn with_all_inner_canvases_mut<F>(&mut self, mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        // (宿主 ScrollView id, Canvas widget 指针)；同一 ScrollView 内可能有多个 Canvas
        let mut found: Vec<(u64, WidgetPtr)> = Vec::new();
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_canvas = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>().is_some(),
                            Err(_) => false,
                        };
                        if is_canvas {
                            found.push((*sid, inner));
                        }
                    }
                }
            }
        }
        let mut count = 0usize;
        for (scroll_id, canvas_ptr) in found {
            if let Ok(mut w) = canvas_ptr.lock() {
                if let Some(canvas) = w.as_any_mut().downcast_mut::<crate::component::widget::canvas::Canvas>() {
                    f(canvas);
                    count += 1;
                }
            }
            // 标脏宿主 ScrollView：使 registry 增量渲染进入该 ScrollView.render。
            self.mark_dirty(scroll_id);
            // 仅 mark_dirty 不足以击穿 ScrollView.render 的「无变化早退」：偏移未变、dirty_children
            // 空、画面可复用、未置 needs_full_redraw 时，ScrollView.render 只复绘边框/滚动条（装饰）
            // 而**跳过内容重绘** → 刚烘焙进内层 Canvas 的新图元被漏画（增量/复用路径成因）。
            // 故把该 Canvas 登记为宿主 ScrollView 的脏子组件，令其走「局部重绘」分支真正重画该画布。
            if let Some(sp) = self.widgets.get(&scroll_id) {
                if let Ok(sw) = sp.lock() {
                    if let Some(scroll) = sw.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                        scroll.mark_child_dirty(&canvas_ptr);
                    }
                }
            }
        }
        count
    }

    /// 只读遍历所有插槽 ScrollView 内部缓存的 Canvas（命中第一个 id 相同即回调返回），
    /// 与 [`with_all_inner_canvases_mut`] 的区别：**只读、绝不 mark_dirty**。
    /// 供 [`crate::ui::widget_factory::WidgetFactory::read_canvas_by_id`] 补扫内层画布——
    /// 放进 ScrollView 的 Canvas 不在主注册表顶层，而在其内部缓存里，仅靠 find_all_canvas_ids 会漏读。
    pub fn read_inner_canvas_by_id<R, F>(&self, id: &str, mut f: F) -> Option<R>
    where
        F: FnMut(&crate::component::widget::canvas::Canvas) -> R,
    {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_tid, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock() {
                            if let Some(canvas) = iw.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>() {
                                if canvas.id == id {
                                    return Some(f(canvas));
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// 复位主注册表与内部缓存中全部 Canvas 的脏子矩形（damage_rects）。
    /// 全帧渲染入口在 `clear` 整帧后、递归渲染前调用：`Canvas::effective_clip` 会在 damage_rects
    /// 非空时把绘制裁剪收窄到脏区并集；若某次增量叠加（如 ECG 平行尺/测幅值拖拽经由
    /// repaint_overlay_damage 遗留 damage_rects）之后发生任何全量重绘（焦点/光标进入/尺寸变化/
    /// 帧不可复用），则裁剪区外像素已被 clear 却不重画，导致大面积白屏。全量路径统一复位可根除。
    pub fn reset_all_canvas_damage(&mut self) {
        // 主注册表 Canvas：widget 藏在 Arc<Mutex> 后，仅需 &self 即可进入其可变引用
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock() {
                if let Some(canvas) = w.as_any_mut().downcast_mut::<crate::component::widget::canvas::Canvas>() {
                    canvas.clear_damage_rects();
                }
            }
        }
        // 内部缓存（插槽 ScrollView 内）Canvas：复用统一遍历，宿主标脏无副作用（全量重绘本就不依赖增量）
        self.with_all_inner_canvases_mut(|canvas| canvas.clear_damage_rects());
    }

    /// 在 ScrollView 等组件的内部缓存 widget 中查找 Canvas 并执行绘制操作。
    /// 用于 update_region 片段创建的 Canvas——它位于插槽 ScrollView 内部缓存，不进主注册表；
    /// 绘制成功后标脏宿主 ScrollView 以触发该区域重绘。返回是否找到并绘制了 Canvas。
    pub fn with_inner_canvas_mut<F>(&mut self, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        let mut target: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_canvas = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>().is_some(),
                            Err(_) => false,
                        };
                        if is_canvas {
                            target = Some((*sid, inner));
                            break;
                        }
                    }
                }
            }
            if target.is_some() {
                break;
            }
        }
        if let Some((scroll_id, canvas_ptr)) = target {
            if let Ok(mut w) = canvas_ptr.lock() {
                if let Some(canvas) = w.as_any_mut().downcast_mut::<crate::component::widget::canvas::Canvas>() {
                    f(canvas);
                }
            }
            // 标脏宿主 ScrollView + 登记该 Canvas 为脏子组件（击穿 ScrollView 无变化早退，
            // 详见 with_all_inner_canvases_mut 同名注释）；canvas 锁已释放后再取 ScrollView 锁。
            self.mark_dirty(scroll_id);
            if let Some(sp) = self.widgets.get(&scroll_id) {
                if let Ok(sw) = sp.lock() {
                    if let Some(scroll) = sw.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                        scroll.mark_child_dirty(&canvas_ptr);
                    }
                }
            }
            return true;
        }
        false
    }

    /// 收集主注册表中**全部** Surface 的 id（多曲面场景需逐个绘制）
    pub fn find_all_surface_ids(&self) -> Vec<u64> {
        let mut ids = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::surface::Surface>().is_some() {
                    ids.push(*id);
                }
            }
        }
        ids
    }

    /// 在 ScrollView 等组件的内部缓存 widget 中查找**全部** Surface 并逐个执行绘制操作。
    /// 用于 update_region 片段创建的 Surface——它们位于插槽 ScrollView 内部缓存，不进主注册表；
    /// 先收集后锁外回调（避免同时持有多把 widget 锁），绘制后标脏各自宿主 ScrollView。
    /// 返回命中并绘制的 Surface 数量。
    pub fn with_all_inner_surfaces_mut<F>(&mut self, mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::surface::Surface),
    {
        let mut found: Vec<(u64, WidgetPtr)> = Vec::new();
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_surface = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::surface::Surface>().is_some(),
                            Err(_) => false,
                        };
                        if is_surface {
                            found.push((*sid, inner));
                        }
                    }
                }
            }
        }
        let mut count = 0usize;
        for (scroll_id, surface_ptr) in found {
            if let Ok(mut w) = surface_ptr.lock() {
                if let Some(surface) = w.as_any_mut().downcast_mut::<crate::component::widget::surface::Surface>() {
                    f(surface);
                    count += 1;
                }
            }
            self.mark_dirty(scroll_id);
        }
        count
    }

    /// [`with_all_inner_surfaces_mut`] 的**谓词增量**变体：逐个回调内部缓存 Surface，仅当回调
    /// 返回 `true`（实际绘制）才标脏其宿主 ScrollView。供连续帧源（如 Camera 帧上屏）配合
    /// [`WidgetFactory::paint_surfaces_matching`] 走增量重绘，避免每帧无差别标脏全部宿主。
    /// 返回命中（回调返回 true）的 Surface 数量。
    pub fn paint_all_inner_surfaces_matching<F>(&mut self, mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::surface::Surface) -> bool,
    {
        let mut found: Vec<(u64, WidgetPtr)> = Vec::new();
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_surface = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::surface::Surface>().is_some(),
                            Err(_) => false,
                        };
                        if is_surface {
                            found.push((*sid, inner));
                        }
                    }
                }
            }
        }
        let mut count = 0usize;
        for (scroll_id, surface_ptr) in found {
            let mut hit = false;
            if let Ok(mut w) = surface_ptr.lock() {
                if let Some(surface) = w.as_any_mut().downcast_mut::<crate::component::widget::surface::Surface>() {
                    hit = f(surface);
                }
            }
            if hit {
                self.mark_dirty(scroll_id);
                count += 1;
            }
        }
        count
    }

    /// 只读探测：主注册表中是否存在前台缓冲为空（尚未成功提交一帧）的 Surface。
    /// 与 [`find_all_surface_ids`] 配合宿主判断是否需补绘，无任何标脏/重绘副作用。
    pub fn any_surface_blank(&self) -> bool {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(surface) = w.as_any().downcast_ref::<crate::component::widget::surface::Surface>() {
                    if !surface.has_content() {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 只读探测：插槽 ScrollView 内部缓存中是否存在前台缓冲为空（未绘制）的 Surface。
    /// 与 [`with_all_inner_surfaces_mut`] 同构但不可变且不标脏，供宿主判断是否需补绘。
    pub fn any_inner_surface_blank(&self) -> bool {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock() {
                            if let Some(surface) = iw.as_any().downcast_ref::<crate::component::widget::surface::Surface>() {
                                if !surface.has_content() {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
        }
        false
    }

    /// 按 `pub_name` 命中一个 RichEditor 并执行回调，随后标脏宿主 widget 触发重绘。
    /// 采用「先收集指针、锁外回调」避免同时持有多把 widget 锁及 `self` 的双重借用。
    /// 返回是否命中并回调。
    pub fn with_richtext_by_name<F>(&mut self, name: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::rich_text::RichEditor),
    {
        // 1. 主注册表路径
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (id, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.pub_name == name {
                        hit = Some((*id, widget_ptr.clone()));
                        break;
                    }
                }
            }
        }
        if let Some((id, ptr)) = hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    f(rich);
                }
            }
            self.mark_dirty(id);
            return true;
        }
        // 2. 内部缓存路径（插槽 ScrollView 内的 RichEditor）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                                .map(|rich| rich.pub_name == name)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    f(rich);
                }
            }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// 只读取指定 `pub_name` 的 RichEditor 纯文本（不标脏），供统计字数等场景使用。未找到返回 `None`。
    pub fn read_richtext_plain(&self, name: &str) -> Option<String> {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.pub_name == name {
                        return Some(rich.plain_text());
                    }
                }
            }
        }
        // 穿透插槽 ScrollView 内部缓存
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock() {
                            if let Some(rich) = iw.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                                if rich.pub_name == name {
                                    return Some(rich.plain_text());
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// 通配版按 DSL 字符串 `id` 命中任意组件并执行回调：泛型参数 `T` 即目标组件类型
    /// （须 `Widget + 'static`），命中后标脏宿主 widget 触发重绘。返回是否命中。
    ///
    /// 查找顺序：① `dsl_index` 索引（构建期按 `id:` 属性登记，与组件类型、与组件是否
    /// 有 `id` 字段均无关）→ ② 主注册表按 `dsl_id()` 比对（兼容旧路径）→ ③ 宿主内部件：
    /// 逐个顶层容器问 [`Widget::inner_dsl_entries`]，覆盖 ScrollView 内容 / Tab 页 /
    /// Splitter 面板 / Dialog、Drawer、FloatLayout 内容区，容器实现内部已递归下钻。
    /// 于是**任何组件、在任何位置，只要写了 `id:` 即可被命中**。
    /// 空 id 直接返回 false，避免误命中未设置 id 的组件。
    pub fn with_widget_by_id<T, F>(&mut self, id: &str, mut f: F) -> bool
    where
        T: Widget + 'static,
        F: FnMut(&mut T),
    {
        if id.is_empty() {
            return false;
        }
        // 0. id 索引路径（方案 C）：构建期已把 DSL `id:` 登记为 dsl_id → widget_id，与组件
        //    类型无关——没有 `id` 字段、未覆写 `Widget::dsl_id` 的组件（Label/Input/Select…）
        //    同样在此命中。类型不符时不短路，继续往下走下钻路径（同 id 可能落在内部件上）。
        if let Some((wid, ptr)) = self.resolve_dsl_id(id) {
            let mut applied = false;
            if let Ok(mut w) = ptr.lock() {
                if let Some(t) = w.as_any_mut().downcast_mut::<T>() {
                    f(t);
                    applied = true;
                }
            }
            if applied {
                self.mark_dirty(wid);
                return true;
            }
        }
        // 1. 主注册表路径：先收集命中的 (widget_id, 指针)，锁外回调，避免同时持有多把 widget 锁
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(t) = w.as_any().downcast_ref::<T>() {
                    if t.dsl_id() == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
                }
            }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(t) = w.as_any_mut().downcast_mut::<T>() {
                    f(t);
                }
            }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 宿主内部件路径：ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog、Drawer、
        //    FloatLayout 内容区的子件都不进主注册表，由宿主自持「DSL id → 子件」明细
        //    （见 Widget::inner_dsl_entries），此处按 id 逐容器询问；容器实现内部已递归
        //    覆盖嵌套情形（Splitter 内嵌 Tab 页、ScrollView 内嵌 ScrollView 等）。
        //    同 id 可能落在多个容器（同模版多页），故命中 id 后仍需确认类型：类型不符
        //    则继续问下一个容器，而非直接放弃。
        //    标脏口径按宿主类型区分：ScrollView 内容在脏区体系内，标脏即重绘；页内/
        //    面板内件在脏区体系外，需整帧重绘才能反映回调改动（与 set_widget_attr 穿透同处理）。
        let mut inner_hit: Option<(u64, WidgetPtr, bool)> = None;
        'hosts: for (host_id, widget_ptr) in self.widgets.iter() {
            // 先取出明细并释放宿主锁，再逐个试锁内部件：避免同时持有多把 widget 锁。
            let (entries, needs_full_redraw) = match widget_ptr.lock() {
                Ok(w) => (w.inner_dsl_entries(), !w.is_scroll_view()),
                Err(_) => continue,
            };
            for (dsl, ptr) in entries {
                if dsl != id {
                    continue;
                }
                let matched = match ptr.lock() {
                    Ok(w) => w.as_any().downcast_ref::<T>().is_some(),
                    Err(_) => false,
                };
                if matched {
                    inner_hit = Some((*host_id, ptr, needs_full_redraw));
                    break 'hosts;
                }
            }
        }
        if let Some((host_id, ptr, needs_full_redraw)) = inner_hit {
            let mut applied = false;
            if let Ok(mut w) = ptr.lock() {
                if let Some(t) = w.as_any_mut().downcast_mut::<T>() {
                    f(t);
                    applied = true;
                }
            }
            if applied {
                if needs_full_redraw {
                    self.mark_dirty_full(host_id);
                } else {
                    self.mark_dirty(host_id);
                }
                return true;
            }
        }
        false
    }

    /// M45·H5（advice §9-1）**只读**版按 DSL id 取组件：不标脏、不改状态，回调收到 `&T`。
    ///
    /// 为何单开一条：[`with_widget_by_id`] 命中后一律 `mark_dirty`（它为「改控件」而设计），
    /// 用它做几何/状态查询会凭空逼出一帧重绘，还要求调用方接受 `&mut`。查询必须无副作用。
    ///
    /// 覆盖档位与 [`with_widget_by_id`] 一致：`dsl_index` 索引 → 主表逐件 → 宿主内部件
    ///（ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog、Drawer、FloatLayout 内容区）。
    pub fn peek_widget_by_id<T, R, F>(&self, id: &str, f: F) -> Option<R>
    where
        T: Widget + 'static,
        F: Fn(&T) -> R,
    {
        if id.is_empty() {
            return None;
        }
        // 1. id 索引路径：类型不符不短路，继续往下按主表/宿主逐级试。
        if let Some((_wid, ptr)) = self.resolve_dsl_id(id) {
            if let Ok(w) = ptr.lock() {
                if let Some(t) = w.as_any().downcast_ref::<T>() {
                    return Some(f(t));
                }
            }
        }
        // 2. 主注册表逐件（未走索引的旧形态：组件自带 `id` 字段且未登记进 `dsl_index`）。
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(t) = w.as_any().downcast_ref::<T>() {
                    if t.dsl_id() == id {
                        return Some(f(t));
                    }
                }
            }
        }
        // 3. 宿主内部件路径：不进主表的子件由宿主自报「DSL id → 子件」明细（递归已含嵌套层）。
        for widget_ptr in self.widgets.values() {
            // 先取完明细并释放宿主锁，再逐个试锁内部件：不同时持多把 widget 锁。
            let entries = match widget_ptr.lock() {
                Ok(w) => w.inner_dsl_entries(),
                Err(_) => continue,
            };
            for (dsl, ptr) in entries {
                if dsl != id {
                    continue;
                }
                if let Ok(w) = ptr.lock() {
                    if let Some(t) = w.as_any().downcast_ref::<T>() {
                        return Some(f(t));
                    }
                }
            }
        }
        None
    }

    /// 按 DSL 字符串 `id` 命中一个 Tree 并执行回调，随后标脏宿主 widget 触发重绘。
    /// 供 View 命令式初始化/刷新树状态（expand_all、set_checked_synced 等）。
    /// 先查主注册表，未命中再穿透插槽 ScrollView 内部缓存。返回是否命中。
    pub fn with_tree_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::tree::Tree),
    {
        // 1. 主注册表路径：先收集指针、锁外回调，避免同时持有多把 widget 锁
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(tree) = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>() {
                    if tree.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
                }
            }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    f(tree);
                }
            }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（update_region 片段中的 Tree 位于插槽 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::tree::Tree>()
                                .map(|tree| tree.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    f(tree);
                }
            }
            self.mark_dirty(scroll_id);
            return true;
        }
        // 3. Splitter 面板路径：嵌套在 SplitterPanel 里的 Tree（如设计器项目树 `project_tree`）
        //    不进主注册表、也不在插槽 ScrollView 内，前两条路径都搜不到——须经 Splitter 递归下钻
        //    children/containers（含嵌套 Splitter/Tab 页内件）按 DSL id 命中。命中后页内容不在脏区
        //    体系内，需标脏宿主 Splitter 整帧重绘（与 `with_tab_by_id` 的 M21·E6 path 3、
        //    `set_tree_data_from_items` 的 M16·S1 Splitter 穿透同口径）。返回是否命中。
        let mut splitter_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    if let Some(inner_ptr) = splitter.find_inner_widget_by_dsl_id(id) {
                        splitter_hit = Some((*sid, inner_ptr));
                        break;
                    }
                }
            }
        }
        if let Some((splitter_id, ptr)) = splitter_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    f(tree);
                }
            }
            self.mark_dirty_full(splitter_id);
            return true;
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 Tab 并执行回调（如运行时切换 `tab_position`），
    /// 命中后标脏宿主 widget 触发重绘。先查主注册表，未命中再穿透插槽 ScrollView 内部缓存
    /// （示例里 Tab 常作为片段注入 content_slot ScrollView，故需内部路径）。返回是否命中。
    pub fn with_tab_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::tab::TabControl),
    {
        // 1. 主注册表路径：先收集指针、锁外回调，避免同时持有多把 widget 锁
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    if tab.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
                }
            }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    f(tab);
                }
            }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（update_region 片段中的 Tab 位于插槽 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::tab::TabControl>()
                                .map(|tab| tab.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    f(tab);
                }
            }
            self.mark_dirty(scroll_id);
            return true;
        }
        // 3. Splitter 面板路径（M21·E6：嵌套在 SplitterPanel 里的 Tab 不进主注册表，
        //    设计器编辑区 editor_tabs 即此形态）——经 Splitter 递归下钻 children/containers 命中。
        //    页集合变化改写 Splitter 自渲染内容且页内件不在脏区体系内，需标脏宿主 Splitter 整帧重绘
        //    （与 set_tree_data_* 的 M16·S1 穿透同处理）。
        let mut splitter_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    if let Some(tab_ptr) = splitter.find_inner_tab(id) {
                        splitter_hit = Some((*sid, tab_ptr));
                        break;
                    }
                }
            }
        }
        if let Some((splitter_id, ptr)) = splitter_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    f(tab);
                }
            }
            self.mark_dirty_full(splitter_id);
            return true;
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 List 并执行回调（如命令式设置选中项索引以同步高亮），
    /// 命中后标脏宿主 widget 触发重绘。先查主注册表，未命中再穿透插槽 ScrollView 内部缓存。
    pub fn with_list_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::list::List),
    {
        // 1. 主注册表路径：先收集指针、锁外回调，避免同时持有多把 widget 锁
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(list) = w.as_any().downcast_ref::<crate::component::widget::list::List>() {
                    if list.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
                }
            }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    f(list);
                }
            }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（update_region 片段中的 List 位于插槽 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::list::List>()
                                .map(|list| list.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    f(list);
                }
            }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 ScrollView 并执行回调（程序化设置横/纵向滚动偏移等，
    /// 如分屏对比里两条滚动条同步联动）。命中后标脏宿主 widget 触发重绘。
    /// 先查主注册表，未命中再穿透插槽 ScrollView 内部缓存（与 Tree/List/Tab 同一惯例）。
    /// 依赖 widget_factory 在 ScrollView 创建时把 DSL `id` 属性写入 `ScrollView::id` 字段。
    pub fn with_scrollview_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::scrollview::ScrollView),
    {
        // 1. 主注册表
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(sv) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    if sv.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
                }
            }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(sv) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    f(sv);
                }
            }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（片段注入的 ScrollView 可能位于另一宿主 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                                .map(|sv| sv.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(sv) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    f(sv);
                }
            }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 MenuBar 并执行回调（动态增删顶级菜单、改写子菜单等），
    /// 命中后标脏宿主 widget 触发重绘。先查主注册表，未命中再穿透插槽 ScrollView 内部缓存。
    pub fn with_menu_bar_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::menu_bar::MenuBar),
    {
        // 1. 主注册表
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(mb) = w.as_any().downcast_ref::<crate::component::widget::menu_bar::MenuBar>() {
                    if mb.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
                }
            }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(mb) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                    f(mb);
                    mb.close_menu();
                }
            }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（update_region 片段中的 MenuBar 位于插槽 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::menu_bar::MenuBar>()
                                .map(|mb| mb.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(mb) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                    f(mb);
                    mb.close_menu();
                }
            }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// M8·F4：按 DSL 字符串 `id` 命中一个 Scene3D 并执行回调（命令式增删实体、改属性等）。
    /// 命中后自动标脏宿主 widget，下帧 present 重新收集视口合成新快照。先查主注册表，
    /// 未命中再穿透插槽 ScrollView 内部缓存（与 Tree/List/MenuBar 同一惯例）。
    /// 仅 `3d` feature 下存在（Scene3D 本体受该门控）。
    #[cfg(feature = "3d")]
    pub fn with_scene3d_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::scene3d::Scene3D),
    {
        // 1. 主注册表
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(s) = w.as_any().downcast_ref::<crate::component::widget::scene3d::Scene3D>() {
                    if s.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
                }
            }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(s) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    f(s);
                }
            }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 插槽 ScrollView 内部缓存
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::scene3d::Scene3D>()
                                .map(|s| s.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(s) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    f(s);
                }
            }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// 按 `name` 命中一个 ContextMenu 并执行回调（动态 set_items / 增删子项）。
    /// 命中后标脏；若菜单正可见则重建其 Overlay 以即时反映新菜单树。返回是否命中。
    pub fn with_context_menu_by_name<F>(&mut self, name: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::context_menu::ContextMenu),
    {
        let id = match self.find_context_menu_id_by_name(name) {
            Some(i) => i,
            None => return false,
        };
        let mut refresh: Option<OverlayEntry> = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(menu) = w.as_any_mut().downcast_mut::<crate::component::widget::context_menu::ContextMenu>() {
                    f(menu);
                    if menu.is_visible {
                        refresh = Some(menu.create_overlay_entry(id, self.window_width, self.window_height));
                    }
                }
            }
        }
        self.mark_dirty(id);
        if let Some(entry) = refresh {
            self.register_overlay(entry);
            self.needs_full_render = true;
        }
        true
    }

    /// 收集主注册表中**全部** Video 的 id（片段外的顶层 Video 直放主注册表时用）
    pub fn find_all_video_ids(&self) -> Vec<u64> {
        let mut ids = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::video::Video>().is_some() {
                    ids.push(*id);
                }
            }
        }
        ids
    }

    /// 在 ScrollView 等组件的内部缓存 widget 中查找**全部** Video 并逐个执行回调
    /// （如加载并播放文件、暂停/继续）。用于 update_region 片段创建的 Video——它们位于
    /// 插槽 ScrollView 内部缓存，不进主注册表；先收集后锁外回调，回调后标脏各自宿主 ScrollView。
    /// 返回命中并回调的 Video 数量。
    pub fn with_all_inner_videos_mut<F>(&mut self, mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::video::Video),
    {
        let mut found: Vec<(u64, WidgetPtr)> = Vec::new();
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_video = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::video::Video>().is_some(),
                            Err(_) => false,
                        };
                        if is_video {
                            found.push((*sid, inner));
                        }
                    }
                }
            }
        }
        let mut count = 0usize;
        for (scroll_id, video_ptr) in found {
            if let Ok(mut w) = video_ptr.lock() {
                if let Some(video) = w.as_any_mut().downcast_mut::<crate::component::widget::video::Video>() {
                    f(video);
                    count += 1;
                }
            }
            self.mark_dirty(scroll_id);
        }
        count
    }

    /// 采集所有 `Video` 的运行期播放态（顶层与 ScrollView 内部缓存），以 `(组件 id, 状态)` 返回，
    /// 供整树重建（resize/热重载）前抓取、重建后回注。不回注则最大化后 Video 引擎（存活于 widget 内）
    /// 随 `clear()` 销毁而音视频中断、画面黑屏（「放大窗口视频消失」问题根因）。
    ///
    /// Video 常位于 update_region 插槽的 ScrollView 内部缓存（不在顶层 widgets），故与
    /// [`get_all_select_states`] 同源经 [`inner_widget_entries`] 一并下钻采集。
    pub fn get_all_video_states(&self) -> Vec<(u64, crate::component::widget::video::VideoRuntimeState)> {
        let mut out = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(v) = w.as_any().downcast_ref::<crate::component::widget::video::Video>() {
                    if let Some(st) = v.capture_runtime_state() {
                        out.push((*id, st));
                    }
                }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock() {
                            if let Some(v) = iw.as_any().downcast_ref::<crate::component::widget::video::Video>() {
                                if let Some(st) = v.capture_runtime_state() {
                                    out.push((iid, st));
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// 重建后按组件 id 回注各 `Video` 运行期播放态（顶层优先，再下钻 ScrollView 内部缓存）。
    pub fn restore_video_states(&mut self, states: &[(u64, crate::component::widget::video::VideoRuntimeState)]) {
        for (widget_id, st) in states {
            self.apply_video_state(*widget_id, st);
        }
    }

    /// 按 id 将一份运行期态写入对应 `Video`：先查顶层，未命中再下钻 ScrollView 内部缓存
    /// （与 [`set_select_selected_indices`] 同模式）。
    fn apply_video_state(&mut self, widget_id: u64, st: &crate::component::widget::video::VideoRuntimeState) -> bool {
        // 1. 顶层 widgets
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(v) = w.as_any_mut().downcast_mut::<crate::component::widget::video::Video>() {
                    v.restore_runtime_state(st);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        // 2. 下钻 ScrollView 内部缓存（插槽片段的 Video 在此；内部子件不在脏区体系，需整帧重绘）
        for (_, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    if let Some(inner_widget) = scroll.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock() {
                            if let Some(v) = inner_w.as_any_mut().downcast_mut::<crate::component::widget::video::Video>() {
                                v.restore_runtime_state(st);
                                self.needs_full_render = true;
                                return true;
                            }
                        }
                        return false;
                    }
                }
            }
        }
        false
    }

    /// 显示 Dialog（注册 Overlay）
    pub fn show_dialog(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    dialog.show();
                    overlay_entry = Some(dialog.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
        }
    }

    /// 隐藏 Dialog（注销 Overlay）
    pub fn hide_dialog(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    dialog.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
            // M34·H2：内容子件在抽屉里展开的下拉/日期面板不属宿主自己，上面那次注销碰不到；
            // 不兼并清理就会成为孤儿浮层挂在 Overlay 层并继续吃掉后续点击。
            self.purge_host_child_overlays(id);
        }
    }

    /// 切换 Dialog 显隐（当前可见则隐藏，反之显示）
    pub fn toggle_dialog(&mut self, id: u64) {
        let is_visible = self.widgets.get(&id).and_then(|widget| {
            widget.lock().ok().and_then(|w| {
                w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>().map(|d| d.is_visible)
            })
        }).unwrap_or(false);
        if is_visible {
            self.hide_dialog(id);
        } else {
            self.show_dialog(id);
        }
    }

    /// 显示 Drawer（注册 Overlay）
    pub fn show_drawer(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    drawer.show();
                    overlay_entry = Some(drawer.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
        }
    }

    /// 隐藏 Drawer（注销 Overlay）
    pub fn hide_drawer(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    drawer.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
            // M34·H2 同上：一并清掉抽屉内容子件留下的孤儿浮层与内层源映射
            self.purge_host_child_overlays(id);
        }
    }

    /// 显示 FloatLayout（注册 Overlay 悬浮面板）
    pub fn show_float_layout(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    fl.show();
                    overlay_entry = Some(fl.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 FloatLayout（注销 Overlay）
    pub fn hide_float_layout(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    fl.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
            self.overlay_inner_sources.remove(&id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 切换 FloatLayout 显隐（当前可见则隐藏，反之显示）
    pub fn toggle_float_layout(&mut self, id: u64) {
        let is_visible = self.widgets.get(&id).and_then(|widget| {
            widget.lock().ok().and_then(|w| {
                w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>().map(|fl| fl.is_visible)
            })
        }).unwrap_or(false);
        if is_visible {
            self.hide_float_layout(id);
        } else {
            self.show_float_layout(id);
        }
    }

    /// 按 name 查找 FloatLayout 的 widget id（供按钮/API 按名切换显隐）
    pub fn find_float_layout_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                    if fl.name == name {
                        return Some(*id);
                    }
                }
            }
        }
        None
    }

    /// 显示 SpeedDial（注册常驻浮层 Overlay：FAB 本体即浮层，收起态仅触发器）。
    /// 常规“随模型状态显隐”无需调用本函数：DSL 写 `visible: {{字段}}`，
    /// 绑定重放会在状态跃变时自动调用（见 [`WidgetRegistry::set_widget_attr`]）。
    pub fn show_speed_dial(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    sd.show();
                    overlay_entry = Some(sd.create_overlay_entry(id));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 SpeedDial（注销常驻浮层 Overlay）
    pub fn hide_speed_dial(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    sd.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
            self.overlay_inner_sources.remove(&id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 切换 SpeedDial 显隐（当前可见则隐藏，反之显示）
    pub fn toggle_speed_dial(&mut self, id: u64) {
        let is_visible = self.widgets.get(&id).and_then(|widget| {
            widget.lock().ok().and_then(|w| {
                w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>().map(|sd| sd.is_visible)
            })
        }).unwrap_or(false);
        if is_visible {
            self.hide_speed_dial(id);
        } else {
            self.show_speed_dial(id);
        }
    }

    /// 按 name 查找 SpeedDial 的 widget id（供按名显隐门面与重建后运行期态回注使用）
    pub fn find_speed_dial_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(sd) = w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>() {
                    if sd.name == name {
                        return Some(*id);
                    }
                }
            }
        }
        None
    }

    /// 采集全部具名 SpeedDial 的运行期态 `(name, is_visible, x, y)`，供整树重建后回注。
    /// 与滚动偏移同理：拖动后的坐标不在 DSL 里，`visible` 若为静态声明也不含运行期切换结果，
    /// 重建后新实例一律复位，表现为悬浮按钮在窗口最大化/缩放等重建时偶发消失或跳回原位，
    /// 须在 `clear()` 前抓出、建树后按 name 回注。
    pub fn get_all_speed_dial_states(&self) -> Vec<(String, bool, f32, f32)> {
        let mut out = Vec::new();
        for (_id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(sd) = w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>() {
                    // 仅记录具名实例：显隐门面按 name 寻址，无名实例无法回注归属
                    if !sd.name.is_empty() {
                        out.push((sd.name.clone(), sd.is_visible, sd.x, sd.y));
                    }
                }
            }
        }
        out
    }

    /// 按 name 恢复 SpeedDial 运行期态：回注显隐与拖拽后坐标，并据此重注册/注销常驻 Overlay。
    /// 幂等：状态与新实例一致且坐标未变时不动 Overlay（build 期已按 DSL 默认正确注册）。
    pub fn restore_speed_dial_states(&mut self, states: &[(String, bool, f32, f32)]) {
        for (name, vis, x, y) in states {
            let Some(id) = self.find_speed_dial_by_name(name) else { continue };
            let Some(widget) = self.widgets.get(&id) else { continue };
            let mut pos_changed = false;
            let mut cur_vis = false;
            if let Ok(mut w) = widget.lock() {
                if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    pos_changed = (sd.x - x).abs() > 0.5 || (sd.y - y).abs() > 0.5;
                    if pos_changed {
                        sd.x = *x;
                        sd.y = *y;
                    }
                    cur_vis = sd.is_visible;
                }
            }
            if *vis {
                // 需重注册：状态跃变（build 期因 DSL 默认不可见未注册）或坐标变化（旧条目捕获了过期坐标）
                if !cur_vis || pos_changed {
                    self.show_speed_dial(id);
                }
            } else if cur_vis {
                // DSL 声明可见但运行期已被隐藏：注销 build 期注册的 Overlay
                self.hide_speed_dial(id);
            }
        }
    }

    /// 查找第一个 FileDialog 类型的 widget id
    pub fn find_file_dialog_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::file_dialog::FileDialog>().is_some() {
                    return Some(*id);
                }
            }
        }
        None
    }

    /// 查找第一个 MessageBox 类型的 widget id
    pub fn find_message_box_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::message_dialog::MessageBox>().is_some() {
                    return Some(*id);
                }
            }
        }
        None
    }

    /// 查找第一个 ProgressDialog 类型的 widget id
    pub fn find_progress_dialog_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::progress_dialog::ProgressDialog>().is_some() {
                    return Some(*id);
                }
            }
        }
        None
    }

    /// 查找第一个 AnimalDialog 类型的 widget id
    pub fn find_animal_dialog_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if w.as_any().downcast_ref::<crate::component::widget::animal_dialog::AnimalDialog>().is_some() {
                    return Some(*id);
                }
            }
        }
        None
    }

    /// 显示 FileDialog：Open 模式直接调起**系统原生**文件选择面板（四端经
    /// [`crate::platform::request_file_pick`] 异步回投，不再走应用内自绘浮层），结果由
    /// [`Self::handle_file_picked`] 按 token 认领并派发 `@confirm`/`@close`；Save/Directory 模式
    /// 暂未接原生（DSL 现仅用 open），仍保持注册 Overlay 自绘浮层、点击任意处关闭（`@close`）的行为。
    pub fn show_file_dialog(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::file_dialog::FileDialog>() {
                    use crate::component::widget::file_dialog::FileDialogMode;
                    // Open 模式且存在可用后端：拉原生面板，记录 token 认领，不注册浮层。
                    let is_open = matches!(dlg.mode, FileDialogMode::Open);
                    if is_open && crate::platform::has_file_picker() {
                        // 幂等守卫：已有在途请求（pick_token 未清）时跳过，避免重复发起原生面板。
                        if dlg.pick_token.is_some() {
                            return;
                        }
                        let token = crate::platform::next_pick_token();
                        // DSL filters 形如 "*.txt"/".png"，折成去点扩展名表归入单一过滤组。
                        let exts: Vec<String> = dlg
                            .filters
                            .iter()
                            .map(|f| f.trim().trim_start_matches('*').trim_start_matches('.').to_string())
                            .filter(|e| !e.is_empty())
                            .collect();
                        let title = dlg.title.clone();
                        let ok = if exts.is_empty() {
                            crate::platform::request_file_pick(token, &title, &[], false)
                        } else {
                            let ext_refs: Vec<&str> = exts.iter().map(|s| s.as_str()).collect();
                            crate::platform::request_file_pick(token, &title, &[("文件", &ext_refs)], false)
                        };
                        if ok {
                            dlg.pick_token = Some(token);
                            return;
                        }
                        // 拉起失败（无 sender 等）：回退自绘浮层，保持原有可关闭语义。
                    }
                    dlg.show();
                    overlay_entry = Some(dlg.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 FileDialog（注销 Overlay）
    pub fn hide_file_dialog(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::file_dialog::FileDialog>() {
                    dlg.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 显示 MessageBox（注册 Overlay）
    pub fn show_message_box(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::message_dialog::MessageBox>() {
                    dlg.show();
                    overlay_entry = Some(dlg.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 MessageBox（注销 Overlay）
    pub fn hide_message_box(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::message_dialog::MessageBox>() {
                    dlg.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 显示 ProgressDialog（注册 Overlay）
    pub fn show_progress_dialog(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::progress_dialog::ProgressDialog>() {
                    dlg.show();
                    overlay_entry = Some(dlg.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 ProgressDialog（注销 Overlay）
    pub fn hide_progress_dialog(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::progress_dialog::ProgressDialog>() {
                    dlg.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 显示 AnimalDialog（注册 Overlay）
    pub fn show_animal_dialog(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::animal_dialog::AnimalDialog>() {
                    dlg.show();
                    overlay_entry = Some(dlg.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 AnimalDialog（注销 Overlay）
    pub fn hide_animal_dialog(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::animal_dialog::AnimalDialog>() {
                    dlg.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 显示 Popup（注册 Overlay）
    pub fn show_popup(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                    popup.show();
                    overlay_entry = Some(popup.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
        }
    }

    /// 按 name 查找 ContextMenu 的 widget id（上下文菜单需按名定位弹出）
    pub fn find_context_menu_id_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(m) = w.as_any().downcast_ref::<crate::component::widget::context_menu::ContextMenu>() {
                    if m.name == name {
                        return Some(*id);
                    }
                }
            }
        }
        None
    }

    /// 在指定窗口坐标弹出命名上下文菜单（名为 `name` 的 ContextMenu，需已声明菜单项）。
    /// 定位到 (x,y)、按项数自适应高度、注册 Overlay 并强制重绘。返回是否命中并弹出。
    pub fn show_context_menu_at(&mut self, name: &str, x: f32, y: f32) -> bool {
        let id = match self.find_context_menu_id_by_name(name) {
            Some(i) => i,
            None => return false,
        };
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(menu) = w.as_any_mut().downcast_mut::<crate::component::widget::context_menu::ContextMenu>() {
                    if menu.items.is_empty() {
                        return false;
                    }
                    menu.show_menu_at(x, y, self.window_width, self.window_height);
                    overlay_entry = Some(menu.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_popup 一致）
            return true;
        }
        false
    }

    /// 隐藏 Popup（注销 Overlay）
    pub fn hide_popup(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                    popup.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
        }
    }

    /// 显示 Tooltip（注册 Overlay）
    pub fn show_tooltip(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(tooltip) = w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>() {
                    tooltip.window_width = self.window_width;
                    tooltip.window_height = self.window_height;
                    tooltip.is_visible = true;
                    tooltip.show_timer = Some(crate::common::time_compat::Instant::now());
                    tooltip.fade_in_progress = 0.0;
                    tooltip.is_fading = true;
                    overlay_entry = Some(tooltip.create_overlay_entry(id));
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
        }
    }

    /// 隐藏 Tooltip（注销 Overlay）
    pub fn hide_tooltip(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(tooltip) = w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>() {
                    tooltip.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
            }
        }
        if should_unregister {
            self.unregister_overlay(id);
        }
    }

    /// 添加一个全局通知（不依赖 UI 声明的 Notification widget）
    /// 返回通知 ID
    pub fn add_notification(
        &mut self,
        title: String,
        message: String,
        message_type: MessageType,
        duration_ms: u64,
        position: crate::component::widget::notification::NotificationPosition,
    ) -> u64 {
        self.notification_id_counter += 1;
        let id = self.notification_id_counter;
        let notification = NotificationOverlay {
            id,
            title,
            message,
            message_type,
            show_time: crate::common::time_compat::Instant::now(),
            duration_ms,
            fade_out_progress: 0.0,
            is_fading_out: false,
            fade_out_duration_ms: 300,
            position,
            width: 300.0,
            height: 60.0,
            margin: 16.0,
        };
        self.notification_entries.push(notification);
        self.needs_full_render = true;
        id
    }

    /// 移除指定 ID 的通知
    pub fn remove_notification(&mut self, id: u64) {
        self.notification_entries.retain(|n| n.id != id);
        self.needs_full_render = true;
    }

    /// 更新所有通知的状态（检查自动关闭和淡出动画）
    /// 返回 true 表示有通知状态发生了变化需要重绘
    pub fn update_notifications(&mut self) -> bool {
        let mut changed = false;
        let mut ids_to_remove = Vec::new();

        for notification in &mut self.notification_entries {
            let disappeared = notification.update();

            if disappeared {
                ids_to_remove.push(notification.id);
                changed = true;
            }
        }

        for id in ids_to_remove {
            self.notification_entries.retain(|n| n.id != id);
        }

        if changed {
            // 通知消失后需要全量渲染来清除残留区域
            self.needs_full_render = true;
        }

        changed
    }

    /// 渲染所有通知（在 overlay 层之后渲染，保证最顶层）
    pub fn render_notifications(&self, render: &mut dyn Render) {
        for notification in &self.notification_entries {
            notification.render(render, self.window_width, self.window_height);
        }
    }

    /// 检查是否有活跃的通知
    pub fn has_notifications(&self) -> bool {
        !self.notification_entries.is_empty()
    }

    /// 检查鼠标点击是否命中了某个通知的关闭按钮
    /// 返回命中通知的 ID（如果有）
    pub fn notification_close_hit_test(&self, mx: f32, my: f32) -> Option<u64> {
        for notification in &self.notification_entries {
            let (x, y) = notification.get_display_position(self.window_width, self.window_height);
            let btn_x = x + notification.width - 24.0;
            let btn_y = y + 4.0;
            let btn_size = 20.0;
            if mx >= btn_x && mx <= btn_x + btn_size && my >= btn_y && my <= btn_y + btn_size {
                return Some(notification.id);
            }
        }
        None
    }

    /// 检查鼠标是否在任意通知区域内
    pub fn notification_hit_test(&self, mx: f32, my: f32) -> bool {
        for notification in &self.notification_entries {
            let (x, y) = notification.get_display_position(self.window_width, self.window_height);
            if mx >= x && mx <= x + notification.width && my >= y && my <= y + notification.height {
                return true;
            }
        }
        false
    }
}

impl Default for WidgetRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 单个组件处于聚焦态时的软键盘类型（1=单行 2=多行 3=数字 4=密码；非聚焦文本件返 0）。
/// 供各容器组件（ScrollView/Dialog/Drawer/FloatLayout/Tab）的 `ime_mode()` 复用，
/// 与 `has_focused_input` 的聚焦判定口径一致。
pub fn ime_mode_of_widget(w: &dyn Widget) -> u8 {
    if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
        if input.is_focused {
            return if input.is_password { 4 } else if input.is_number { 3 } else { 1 };
        }
    }
    if let Some(ta) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
        if ta.is_focused {
            return 2;
        }
    }
    if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
        if rich.is_focused {
            return 2;
        }
    }
    0
}

/// 取组件在 DSL 中声明的字符串 `id`（`id: "xxx"`）；未声明或非字符串返回 `None`。
///
/// 供宿主内部件（ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog、Drawer、
/// FloatLayout 内容区）旁挂 id 明细使用：这些子件不进主注册表，无法经
/// [`WidgetRegistry::register_dsl_id`] 寻址，只能由宿主自持「DSL id → 子件」明细，
/// 见 [`Widget::inner_dsl_entries`]。
///
/// 不读组件已回填的 [`Widget::dsl_id`]，直接看模板属性，因此与组件是否有 `id` 字段无关。
pub fn component_dsl_id(component: &Component) -> Option<String> {
    get_attr_string(component, "id")
}

/// 统一对外入口：调用 [`create_widget_inner`] 构建控件后，把 DSL `id:` 字符串回填到
/// 覆写了 [`Widget::set_dsl_id`] 的组件（当前含 Button/Tree/List/Tab/Table/ScrollView/
/// MenuBar/Canvas/Code/Mask/MouseArea/Surface/SpeedDial/FloatLayout/Scene3D 等带
/// `id: String` 字段的组件）。无 `id` 字段的组件默认 no-op，行为不变。
///
/// 注意回填的目的**已不是**让主注册表组件或宿主内部件按 id 可寻址——前者由
/// [`WidgetRegistry::register_dsl_id`] 索引承担（见 `WidgetFactory::build_widgets_recursive`），
/// 后者由容器的 [`Widget::inner_dsl_entries`] 明细承担，二者均直接读 `id:` 属性，
/// 与组件有没有 `id` 字段无关。此处回填只为让「持有 `id: String` 字段的组件」自己知道
/// 自己的 DSL id（供其内部逻辑/旧调用点使用），无此字段的组件默认 no-op，行为不变。
pub fn create_widget(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
    // 通用显隐位 `hidden: true`：不创建控件（全局唯一收口点，覆盖主递归与
    // ScrollView/Dialog/Drawer/FloatLayout/Tab/Badge 等所有宿主内部创建）。
    // 布局层已对该节点推零尺寸空占位，故此处直接返回 None 即实现 display:none 语义。
    if huiyu_gui_ui::tree::locate::is_hidden_component(component) {
        return None;
    }
    let widget = create_widget_inner(component, layout, dpi);
    if let (Some(ptr), Some(id)) = (&widget, get_attr_string(component, "id")) {
        if let Ok(mut w) = ptr.lock() {
            w.set_dsl_id(&id);
        }
    }
    widget
}

fn create_widget_inner(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
    let tag = component.tag.as_str();
    tracing::debug!("Creating widget: {} with layout x={}, y={}, w={}, h={}", 
                    tag, layout.x, layout.y, layout.width, layout.height);
    
    match tag {
        "Button" => {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let font_size = get_attr_float(component, "font-size");
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            
            let mut button = crate::component::widget::button::Button::new(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            button.border_width = border_width;
            button.border_color = border_color;
            if let Some(fs) = font_size {
                button.set_font_size(fs);
            }

            // 语义类型（Element 风格）：type / plain / round / circle。
            // type 为空串时下列属性不产生任何视觉影响（完全沿用主题，零回归）。
            if let Some(t) = get_attr_string(component, "type") {
                button.btn_type = t;
            }
            if let Some(v) = get_attr_bool(component, "plain") {
                button.is_plain = v;
            }
            if let Some(v) = get_attr_bool(component, "round") {
                button.is_round = v;
            }
            if let Some(v) = get_attr_bool(component, "circle") {
                button.is_circle = v;
            }
            // 尺寸预设：size 统一设置 height/font-size/icon/border-radius；
            // 显式 height/font-size/icon-width/icon-height/border-radius 在下方逐个覆盖，保证显式值优先。
            if let Some(s) = get_attr_string(component, "size") {
                button.btn_size = s;
            }
            button.apply_size();
            // type 按钮未显式给 border-radius 时缺省 4px 圆角（对齐 Element 观感）；
            // 未写 type 时保持历史方角（显式 border-radius 依旧优先）。
            // 优先级：显式 border-radius > size 预设（apply_size 已设） > type 兜底。
            if border_radius.is_some() {
                button.border_radius = border_radius.unwrap();
            } else if button.btn_size.is_empty() {
                button.border_radius = if button.btn_type.is_empty() { 0.0 } else { 4.0 };
            }

            if let Some(bg) = get_attr_string(component, "background-color") {
                button.bg_color = Some(bg);
            }
            if let Some(c) = get_attr_string(component, "color") {
                button.text_color = Some(c);
            }
            // 图标：支持仅有图标无文本；构建期解码缓存，绘制尺寸可用 icon-width/height 覆盖。
            if let Some(icon) = get_attr_url(component, "icon") {
                button.set_icon(&icon);
            }
            if let Some(iw) = get_attr_float(component, "icon-width") {
                button.icon_width = iw;
            }
            if let Some(ih) = get_attr_float(component, "icon-height") {
                button.icon_height = ih;
            }
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;

                if let Some(color) = pseudo_color(hover_attrs, "background-color") {
                    button.hover_bg_color = Some(color);
                } else if !hover_attrs.contains_key("background-color") {
                    // :hover 块存在但未声明 background-color：默认透明，避免回落主题 button_bg_hover
                    // 把自定义/透明底色盖成主题白底（此前须手写 `background-color: transparent` 才能抑制）。
                    button.hover_bg_color = Some("transparent".to_string());
                }
                if let Some(color) = pseudo_color(hover_attrs, "border-color") {
                    button.hover_border_color = Some(color);
                }
                if let Some(color) = pseudo_color(hover_attrs, "color") {
                    button.hover_text_color = Some(color);
                }
            }
            
            // :clicked 伪类——点击后锁定的选中态样式，与 :hover 对称。
            if !component.clicked_attributes.is_empty() {
                let clicked_attrs = &component.clicked_attributes;

                if let Some(color) = pseudo_color(clicked_attrs, "background-color") {
                    button.clicked_bg_color = Some(color);
                }
                if let Some(color) = pseudo_color(clicked_attrs, "border-color") {
                    button.clicked_border_color = Some(color);
                }
                if let Some(color) = pseudo_color(clicked_attrs, "color") {
                    button.clicked_text_color = Some(color);
                }
            }

            // :pressed 伪类——鼠标按住不放期间的即时态样式，与 :hover/:clicked 对称。
            if !component.pressed_attributes.is_empty() {
                let pressed_attrs = &component.pressed_attributes;

                if let Some(color) = pseudo_color(pressed_attrs, "background-color") {
                    button.pressed_bg_color = Some(color);
                }
                if let Some(color) = pseudo_color(pressed_attrs, "border-color") {
                    button.pressed_border_color = Some(color);
                }
                if let Some(color) = pseudo_color(pressed_attrs, "color") {
                    button.pressed_text_color = Some(color);
                }
            }

            // :active 伪类——【当前项选中/激活】态样式（常驻导航层用），与 :hover/:clicked/:pressed 对称。
            if !component.active_attributes.is_empty() {
                let active_attrs = &component.active_attributes;

                if let Some(color) = pseudo_color(active_attrs, "background-color") {
                    button.active_bg_color = Some(color);
                } else if !active_attrs.contains_key("background-color") {
                    // :active 块存在但未声明 background-color：默认透明（与 :hover 同口径），
                    // 避免选中态回落主题底色盖住当前项原本背景。
                    button.active_bg_color = Some("transparent".to_string());
                }
                if let Some(color) = pseudo_color(active_attrs, "border-color") {
                    button.active_border_color = Some(color);
                }
                if let Some(color) = pseudo_color(active_attrs, "color") {
                    button.active_text_color = Some(color);
                }
                if let Some(color) = pseudo_color(active_attrs, "active-bar-color") {
                    button.active_bar_color = Some(color);
                }
                if let Some(AttrValue::Number(n, _)) = active_attrs.get("active-bar-width") {
                    button.active_bar_width = *n;
                }
            }

            // 初值与互斥选组：`active: true` 设首帧 active；`active-group`/`active-value` 供 registry 建索引。
            let declared_active = get_attr_bool(component, "active").unwrap_or(false);
            if declared_active {
                button.is_active = true;
            }
            let declared_group = get_attr_string(component, "active-group");
            if let Some(g) = declared_group.clone() {
                button.active_group = Some(g);
            }
            let declared_value = get_attr_string(component, "active-value");
            if let Some(v) = declared_value.clone() {
                button.active_value = Some(v);
            }
            // M49·H9（advice §15-3）：声明了选中语义却整条没写 `:active` 块 ⇒ 构建期告警一次。
            // 这类按钮的选中态只能吃框架兜底（primary 底 + on-primary 字），与作者给常态配的样式
            // 多半不是一回事；而改造前**没有任何提示**（advice §15 的病例「浅灰底 + 白字」全靠
            // 肉眼看截图发现）。去重按 DSL 上稳定的 `text|group|value`：整树重建（resize / 热重载 /
            // hidden 切换）会反复走同一分支，不去重会把日志刷满；id 会随重建翻新，故不用 id。
            if lacks_active_block(component) {
                let key = format!("{}|{}|{}", text, declared_group.as_deref().unwrap_or("-"), declared_value.as_deref().unwrap_or("-"));
                if should_warn_missing_active(&key) {
                    tracing::warn!(
                        "Button(text='{}'{}) 声明了选中态却没写 `:active` 块 ⇒ 选中样式将吃主题兜底\
                         （primary 底色 + on-primary 文字），与常态样式不一致；建议显式声明\
                         `:active {{ background-color: …, color: … }}`",
                        text,
                        declared_group.as_deref().map(|g| format!(", active-group: '{}'", g)).unwrap_or_default()
                    );
                }
            }
            // 禁用态：工厂臂历史遗漏，而 Link/Input/CheckBox 均在此阶段读 `disabled`。
            // 补齐后 DSL `disabled: true` 才真正落到 `is_disabled`——type 的禁用配色
            // 与 handle_click/hover/press 的拦截都依赖该字段。
            if let Some(d) = get_attr_bool(component, "disabled") {
                button.is_disabled = d;
            }
            
            tracing::debug!("Created Button: text={}, font_size={:?}, border_width={:?}, border_radius={:?}", 
                text, font_size, border_width, button.border_radius);
            Some(Arc::new(Mutex::new(Box::new(button) as Box<dyn Widget>)))
        }
        "Link" => {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let font_size = get_attr_float(component, "font-size").unwrap_or(14.0);
            let mut link = crate::component::widget::link::Link::new(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            link.set_font_size(font_size);
            if let Some(t) = get_attr_string(component, "type") {
                link.link_type = crate::component::widget::link::LinkType::from_str(&t);
            }
            if let Some(u) = get_attr_bool(component, "underline") {
                link.underline = u;
            }
            if let Some(d) = get_attr_bool(component, "disabled") {
                link.set_enabled(!d);
            }
            if let Some(href) = get_attr_string(component, "href") {
                link.href = Some(href);
            }
            if let Some(target) = get_attr_string(component, "target") {
                link.target = Some(target);
            }
            if let Some(icon) = get_attr_string(component, "icon") {
                link.icon = Some(icon);
            }
            if let Some(c) = get_attr_string(component, "color") {
                link.text_color = Some(c);
            }
            tracing::debug!("Created Link: text={}, type={:?}, underline={}", text, link.link_type, link.underline);
            Some(Arc::new(Mutex::new(Box::new(link) as Box<dyn Widget>)))
        }
        "FormItem" => {
            use crate::component::widget::form::{FormItem, FormRule, LabelPosition};
            let mut form_item = FormItem::new(layout.x, layout.y, layout.width, layout.height);
            form_item.label = get_attr_string(component, "label").unwrap_or_default();
            form_item.label_width = get_attr_float(component, "label-width").unwrap_or(80.0);
            if let Some(p) = get_attr_string(component, "label-position") {
                form_item.label_position = LabelPosition::from_str(&p);
            }
            if let Some(prop) = get_attr_string(component, "prop") {
                form_item.prop = prop;
            }
            if let Some(r) = get_attr_bool(component, "required") {
                form_item.required = r;
            } else if get_attr_string(component, "required").as_deref() == Some("true") {
                form_item.required = true;
            }
            if let Some(sm) = get_attr_bool(component, "show-message") {
                form_item.show_message = sm;
            }
            if let Some(ha) = get_attr_bool(component, "hide-required-asterisk") {
                form_item.hide_required_asterisk = ha;
            }
            if let Some(fs) = get_attr_float(component, "font-size") {
                form_item.font_size = fs;
            }
            // 校验规则
            let mut rule = FormRule::default();
            rule.min = get_attr_float(component, "min").map(|v| v as f64);
            rule.max = get_attr_float(component, "max").map(|v| v as f64);
            rule.min_length = get_attr_float(component, "min-length").or_else(|| get_attr_float(component, "minlength")).map(|v| v as usize);
            rule.max_length = get_attr_float(component, "max-length").or_else(|| get_attr_float(component, "maxlength")).map(|v| v as usize);
            rule.pattern = get_attr_string(component, "pattern");
            rule.vtype = get_attr_string(component, "type");
            rule.message = get_attr_string(component, "message");
            form_item.rules = rule;
            tracing::debug!("Created FormItem: label={}, prop={}, required={}, label_width={}", form_item.label, form_item.prop, form_item.required, form_item.label_width);
            Some(Arc::new(Mutex::new(Box::new(form_item) as Box<dyn Widget>)))
        }
        "Label" | "Text" => {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let font_size = get_attr_float(component, "font-size").unwrap_or(14.0);
            let color = get_attr_color(component, "color").unwrap_or(crate::theme::get_theme().label_text_color);
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            
            let mut label = crate::component::widget::label::Label::with_size(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            label.set_font_size(font_size);
            label.set_color(color);
            label.border_width = border_width;
            label.border_color = border_color;
            label.border_radius = border_radius.unwrap_or(0.0);

            // 多行/自动换行开关：为 true 时按控件宽度对文本软换行（见 Label::render_multiline）。
            if let Some(multiline) = get_attr_bool(component, "multiline") {
                label.multiline = multiline;
            }

            // 多行行高：`line-height`（兼容下划线写法）。缺省 0 → 自动 `font_size + 4.0`；
            // 显式值同时参与渲染侧与布局估算侧（同源，见 Label::effective_line_height），
            // 用于长描述需要更大/更紧行距时撑开或收紧 wrap_content 盒高。
            if let Some(lh) = get_attr_float(component, "line-height").or_else(|| get_attr_float(component, "line_height")) {
                label.set_line_height(lh);
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                label.set_background_style(bg_color);
            }
            
            // 文字对齐取自主引擎**同一出口**（[`effective_h_align`] / [`effective_v_align`]，
            // 词表唯一来源 `locate.rs::gravity_pair`）：M29·G0 定案 `gravity`/`align` 是
            // `h-align`+`v-align` 的双轴简写，此前这里只认逐轴声明，写 `gravity: center` 的
            // Label 文字仍贴左上——简写与逐轴不等价，正是「登记了但没人消费」的形态。
            // 缺省传**本控件自有默认**（水平 left、垂直 center，见 `label::Label::new`），
            // 而不是布局轴的 top：未写任何对齐属性的既有页面逐位不变。
            match effective_h_align(component, "left").to_lowercase().as_str() {
                "center" => label.set_h_align(crate::component::widget::label::HAlign::Center),
                "right" => label.set_h_align(crate::component::widget::label::HAlign::Right),
                _ => label.set_h_align(crate::component::widget::label::HAlign::Left),
            }
            match effective_v_align(component, "center").to_lowercase().as_str() {
                "center" => label.set_v_align(crate::component::widget::label::VAlign::Center),
                "bottom" => label.set_v_align(crate::component::widget::label::VAlign::Bottom),
                _ => label.set_v_align(crate::component::widget::label::VAlign::Top),
            }
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    label.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("color") {
                    label.hover_color = Some(color.clone());
                }
            }
            
            tracing::debug!("Created Label: text={}, font_size={}, h_align={:?}, v_align={:?}, border_width={:?}, border_radius={:?}", 
                text, font_size, label.h_align, label.v_align, border_width, label.border_radius);
            Some(Arc::new(Mutex::new(Box::new(label) as Box<dyn Widget>)))
        }
        "Input" | "TextInput" | "InputNumber" => {
            let mut input = crate::component::widget::input::Input::new();
            input.x = layout.x;
            input.y = layout.y;
            input.width = layout.width;
            input.height = layout.height;
            
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                input.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                input.set_text(&value);
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                input.font_size = font_size;
            }
            
            if let Some(prefix_icon) = get_attr_url(component, "prefix-icon") {
                input.prefix_icon = Some(prefix_icon);
            }
            if let Some(width) = get_attr_float(component, "prefix-icon-width") {
                input.prefix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "prefix-icon-height") {
                input.prefix_icon_height = height;
            }
            
            if let Some(suffix_icon) = get_attr_url(component, "suffix-icon") {
                input.suffix_icon = Some(suffix_icon);
            }
            if let Some(width) = get_attr_float(component, "suffix-icon-width") {
                input.suffix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "suffix-icon-height") {
                input.suffix_icon_height = height;
            }
            
            if let Some(clearable) = get_attr_bool(component, "clearable") {
                input.is_clearable = clearable;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                input.is_readonly = readonly;
            }
            if let Some(disabled) = get_attr_bool(component, "disabled") {
                input.is_disabled = disabled;
            }
            if let Some(password) = get_attr_bool(component, "password") {
                input.is_password = password;
            }
            // show-password：是否以明文呈现（初始态）；show-password-icon：是否显示右侧切换按钮（眼睛）。
            if let Some(revealed) = get_attr_bool(component, "show-password") {
                input.password_revealed = revealed;
            }
            if let Some(show_icon) = get_attr_bool(component, "show-password-icon") {
                input.show_password_icon = show_icon;
            }
            // 眼睛显隐图标可自定义字形（文本/emoji），明文/密文两态分别可配；未配置则回退内置程序化眼睛。
            if let Some(icon) = get_attr_string(component, "password-hidden-icon") {
                input.password_hidden_icon = Some(icon);
            }
            if let Some(icon) = get_attr_string(component, "password-visible-icon") {
                input.password_visible_icon = Some(icon);
            }
            if let Some(maxlength) = get_attr_float(component, "maxlength") {
                input.maxlength = Some(maxlength as usize);
            }
            if let Some(minlength) = get_attr_float(component, "minlength") {
                input.minlength = Some(minlength as usize);
            }

            if let Some(border_width) = get_attr_float(component, "border-width") {
                input.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                input.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                input.border_radius = border_radius;
            }

            if let Some(bg) = get_attr_color_style(component, "background-color") {
                input.background_color = Some(bg);
            }
            if let Some(fg) = get_attr_color(component, "color") {
                input.foreground_color = fg;
            }
            if let Some(pc) = get_attr_color(component, "placeholder-font-color") {
                input.placeholder_color = pc;
            }
            if let Some(pfs) = get_attr_float(component, "placeholder-font-size") {
                input.placeholder_font_size = pfs;
            }
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    input.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("border-color") {
                    input.hover_border_color = Some(color.clone());
                }
            }

            // ===== InputNumber：数字步进模式（复用 Input，仅追加数值约束与步进按钮）=====
            if component.tag == "InputNumber" {
                input.is_number = true;
                input.controls = get_attr_bool(component, "controls").unwrap_or(true);
                // 数值属性：兼容 Number 与字符串（如负数 "-10"）两种写法
                let num = |key: &str| -> Option<f64> {
                    get_attr_float(component, key)
                        .map(|v| v as f64)
                        .or_else(|| get_attr_string(component, key).and_then(|s| s.trim().parse::<f64>().ok()))
                };
                if let Some(v) = num("min") { input.min = v; }
                if let Some(v) = num("max") { input.max = v; }
                if let Some(v) = num("step") { if v != 0.0 { input.step = v; } }
                if let Some(v) = num("precision") { input.precision = Some(v as usize); }
                if let Some(v) = get_attr_string(component, "controls-position") { input.controls_position = v; }
                // value 以 Number 书写时（get_attr_string 不识别 Number），补一次数值读取
                if input.text.is_empty() {
                    if let Some(v) = num("value") { input.set_text_number(v); }
                }
                // 归一化初值到 [min,max] 并按精度格式化
                input.normalize_number();
                // 计算步进按钮宽度并把其占位预留进内边距（文本/光标/命中判定自动避让）
                let bw = input.height.min(40.0).max(24.0);
                input.step_button_width = bw;
                if input.controls {
                    if input.controls_position == "right" {
                        input.padding_right += bw;
                    } else {
                        input.padding_left += bw;
                        input.padding_right += bw;
                    }
                }
                // 数字框默认无占位文案（除非显式配置）
                if input.placeholder == "Enter text..." {
                    input.placeholder.clear();
                }
            }
            
            tracing::debug!("Created Input: placeholder={:?}, prefix_icon={:?}, suffix_icon={:?}, clearable={}, readonly={}, border_width={:?}, border_radius={}", 
                           input.placeholder, input.prefix_icon, input.suffix_icon, input.is_clearable, input.is_readonly, input.border_width, input.border_radius);
            Some(Arc::new(Mutex::new(Box::new(input) as Box<dyn Widget>)))
        }
        "TextArea" | "Textarea" => {
            let mut textarea = crate::component::widget::textarea::TextArea::new();
            textarea.x = layout.x;
            textarea.y = layout.y;
            textarea.width = layout.width;
            textarea.height = layout.height;

            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                textarea.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                // DSL 不处理转义，示例中以字面 \n 表达换行，这里还原为真实换行以演示多行
                textarea.set_text(&value.replace("\\n", "\n"));
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                textarea.font_size = font_size;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                textarea.is_readonly = readonly;
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                textarea.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                textarea.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                textarea.border_radius = border_radius;
            }
            if let Some(line_height) = get_attr_float(component, "line-height") {
                textarea.line_height = line_height;
            }
            if let Some(rows) = get_attr_float(component, "rows") {
                textarea.rows = rows as u32;
                textarea.height = textarea.calc_height_from_rows();
            }
            if let Some(wrap) = get_attr_bool(component, "wrap") {
                textarea.wrap = wrap;
            }
            // resize：右下角可拖拽调整尺寸的握把开关。update_region/#[view] 均经
            // create_widget 构建，静态布尔属性不会被通用 @event/绑定循环应用，必须显式读取。
            if let Some(resize) = get_attr_bool(component, "resize") {
                textarea.resize = resize;
            }
            if let Some(maxlength) = get_attr_float(component, "maxlength") {
                textarea.maxlength = Some(maxlength as usize);
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开）：
            // `scroll-easing="off"` 关闭补间追及，`scroll-inertia="off"` 关闭松手滑行；
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                textarea.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                textarea.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            tracing::debug!("Created TextArea: placeholder={:?}, readonly={}, border_radius={}", 
                           textarea.placeholder, textarea.is_readonly, textarea.border_radius);
            Some(Arc::new(Mutex::new(Box::new(textarea) as Box<dyn Widget>)))
        }
        "RichEditor" | "RichText" => {
            let mut rich = crate::component::widget::rich_text::RichEditor::new();
            rich.x = layout.x;
            rich.y = layout.y;
            rich.width = layout.width;
            rich.height = layout.height;

            if let Some(name) = get_attr_string(component, "name").or_else(|| get_attr_string(component, "id")) {
                rich.pub_name = name;
            }
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                rich.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                rich.set_text(&value.replace("\\n", "\n"));
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                rich.font_size = font_size;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                rich.is_readonly = readonly;
            }
            if let Some(rows) = get_attr_float(component, "rows") {
                rich.rows = rows as u32;
                rich.height = rich.calc_height_from_rows();
            }
            if let Some(line_height) = get_attr_float(component, "line-height") {
                rich.line_height = line_height;
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                rich.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                rich.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                rich.border_radius = border_radius;
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                rich.background_color = Some(bg);
            }
            if let Some(fg) = get_attr_color(component, "color") {
                rich.foreground_color = fg;
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开）：
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                rich.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                rich.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            tracing::debug!("Created RichEditor: name={:?}, placeholder={:?}, readonly={}",
                           rich.pub_name, rich.placeholder, rich.is_readonly);
            Some(Arc::new(Mutex::new(Box::new(rich) as Box<dyn Widget>)))
        }
        "Image" => {
            let mut image = crate::component::widget::image::Image::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(src) = get_attr_string(component, "src") {
                image.set_src(&src);
            }
            if let Some(fit) = get_attr_string(component, "fit") {
                image.set_fit(match fit.as_str() {
                    "contain" | "Contain" => crate::component::widget::image::ImageFit::Contain,
                    "cover" | "Cover" => crate::component::widget::image::ImageFit::Cover,
                    "fill" | "Fill" => crate::component::widget::image::ImageFit::Fill,
                    "fit-width" | "FitWidth" => crate::component::widget::image::ImageFit::FitWidth,
                    "fit-height" | "FitHeight" => crate::component::widget::image::ImageFit::FitHeight,
                    "scale-down" | "ScaleDown" => crate::component::widget::image::ImageFit::ScaleDown,
                    "none" | "None" => crate::component::widget::image::ImageFit::None,
                    _ => crate::component::widget::image::ImageFit::Fill,
                });
            }
            if let Some(radius) = get_attr_float(component, "border-radius") {
                image.set_border_radius(radius);
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                image.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                image.border_color = Some(bc);
            }
            
            tracing::debug!("Created Image");
            Some(Arc::new(Mutex::new(Box::new(image) as Box<dyn Widget>)))
        }
        "Video" => {
            let mut video = crate::component::widget::video::Video::new(
                layout.x, layout.y, layout.width, layout.height
            );
            // handle（原生 <video> 叠加层句柄）：仅 Web 端读取；优先 .ui 声明的 id，
            // 缺省以组件数字 id 兜底保证全局唯一（与 Html 同款）。
            if let Some(id) = get_attr_string(component, "id") {
                video.handle = id;
            } else {
                video.handle = format!("video_{}", component.id);
            }
            // 先设控制属性，最后设 src 触发加载（加载时读取当前 autoplay/loop/volume/fps）
            if let Some(fit) = get_attr_string(component, "fit") {
                video.set_attr("fit", &fit);
            }
            if let Some(bg) = get_attr_string(component, "background-color") {
                video.set_attr("background-color", &bg);
            }
            if let Some(v) = get_attr_bool(component, "autoplay") {
                video.set_attr("autoplay", if v { "true" } else { "false" });
            }
            if let Some(v) = get_attr_bool(component, "loop") {
                video.set_attr("loop", if v { "true" } else { "false" });
            }
            if let Some(v) = get_attr_float(component, "volume") {
                video.set_attr("volume", &v.to_string());
            }
            if let Some(v) = get_attr_float(component, "fps") {
                video.set_attr("fps", &v.to_string());
            }
            video.has_time_cb = component.attributes.contains_key("@time");
            video.has_ended_cb = component.attributes.contains_key("@ended");
            if let Some(src) = get_attr_string(component, "src") {
                video.set_attr("src", &src);
            }
            tracing::debug!("Created Video");
            Some(Arc::new(Mutex::new(Box::new(video) as Box<dyn Widget>)))
        }
        "Audio" => {
            let mut audio = crate::component::widget::audio::Audio::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(v) = get_attr_bool(component, "autoplay") {
                audio.set_attr("autoplay", if v { "true" } else { "false" });
            }
            if let Some(v) = get_attr_bool(component, "loop") {
                audio.set_attr("loop", if v { "true" } else { "false" });
            }
            if let Some(v) = get_attr_float(component, "volume") {
                audio.set_attr("volume", &v.to_string());
            }
            audio.has_time_cb = component.attributes.contains_key("@time");
            audio.has_ended_cb = component.attributes.contains_key("@ended");
            if let Some(src) = get_attr_string(component, "src") {
                audio.set_attr("src", &src);
            }
            tracing::debug!("Created Audio");
            Some(Arc::new(Mutex::new(Box::new(audio) as Box<dyn Widget>)))
        }
        "QrCode" | "QRCode" | "Qrcode" => {
            let mut qr = crate::component::widget::qr_code::QrCode::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(level) = get_attr_string(component, "level") {
                qr.ec_level = match level.to_uppercase().as_str() {
                    "L" => qrcode::EcLevel::L,
                    "Q" => qrcode::EcLevel::Q,
                    "H" => qrcode::EcLevel::H,
                    _ => qrcode::EcLevel::M,
                };
            }
            if let Some(qz) = get_attr_float(component, "quiet-zone") {
                qr.quiet_zone = qz as u32;
            }
            if let Some(c) = get_attr_color(component, "color") {
                qr.color = c;
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                qr.background_color = bg;
            }
            // data 放最后设置，触发按最终等级/内容编码
            if let Some(data) = get_attr_string(component, "data")
                .or_else(|| get_attr_string(component, "value"))
                .or_else(|| get_attr_string(component, "text")) {
                qr.set_data(&data);
            }
            tracing::debug!("Created QrCode at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(qr) as Box<dyn Widget>)))
        }
        "Barcode" | "BarCode" | "BARCODE" => {
            let mut bar = crate::component::widget::barcode::Barcode::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(c) = get_attr_color(component, "color") {
                bar.color = c;
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                bar.background_color = bg;
            }
            if let Some(st) = get_attr_bool(component, "show-text") {
                bar.show_text = st;
            }
            if let Some(fs) = get_attr_float(component, "font-size") {
                bar.font_size = fs;
            }
            if let Some(data) = get_attr_string(component, "data")
                .or_else(|| get_attr_string(component, "value"))
                .or_else(|| get_attr_string(component, "text")) {
                bar.set_data(&data);
            }
            tracing::debug!("Created Barcode at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(bar) as Box<dyn Widget>)))
        }
        "Slider" => {
            let mut slider = crate::component::widget::slider::Slider::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(min) = get_attr_float(component, "min") {
                if let Some(max) = get_attr_float(component, "max") {
                    slider.set_range(min, max);
                }
            }
            if let Some(value) = get_attr_float(component, "value") {
                slider.set_value(value);
            }
            if let Some(step) = get_attr_float(component, "step") {
                slider.set_step(step);
            }
            if let Some(direction) = get_attr_string(component, "orientation") {
                match direction.to_lowercase().as_str() {
                    "vertical" | "v" => slider.set_orientation(crate::component::widget::common::LayoutDirection::Vertical),
                    _ => slider.set_orientation(crate::component::widget::common::LayoutDirection::Horizontal),
                }
            }
            if let Some(show_value) = get_attr_bool(component, "show-value") {
                slider.show_value = show_value;
            }
            // 图标切换（正常/悬停/拖拽三种状态，绘制在手柄上）
            if let Some(icon) = get_attr_string(component, "icon") {
                slider.set_icon(&icon);
            }
            if let Some(icon) = get_attr_string(component, "hover-icon") {
                slider.set_hover_icon(&icon);
            }
            if let Some(icon) = get_attr_string(component, "active-icon") {
                slider.set_active_icon(&icon);
            }
            // 滑轨样式设置
            if let Some(color) = get_attr_string(component, "track-color") {
                slider.set_attr("track-color", &color);
            }
            if let Some(color) = get_attr_string(component, "fill-color") {
                slider.set_attr("fill-color", &color);
            }
            if let Some(color) = get_attr_string(component, "handle-color") {
                slider.set_attr("handle-color", &color);
            }
            if let Some(v) = get_attr_float(component, "handle-width") {
                slider.handle_width = v;
            }
            if let Some(v) = get_attr_float(component, "handle-height") {
                slider.handle_height = v;
            }
            if let Some(v) = get_attr_float(component, "track-thickness") {
                slider.track_thickness = v;
            }
            // 区间（双柄）模式：先开启区间（联动上界初值），再按声明覆写上界
            if let Some(on) = get_attr_bool(component, "range") {
                slider.set_range_mode(on);
            }
            if let Some(ev) = get_attr_float(component, "end-value") {
                slider.set_end_value(ev);
            }
            // 样式设置：手柄形状 / 分段刻度 / 区间选中段独立色
            if let Some(shape) = get_attr_string(component, "handle-shape") {
                slider.handle_shape = shape;
            }
            if let Some(marks) = get_attr_bool(component, "show-marks") {
                slider.show_marks = marks;
            }
            if let Some(color) = get_attr_string(component, "range-color") {
                slider.set_attr("range-color", &color);
            }

            tracing::debug!("Created Slider at ({}, {}) size ({}, {}), value={}, range=[{}, {}]",
                layout.x, layout.y, layout.width, layout.height, slider.value, slider.min_value, slider.max_value);
            Some(Arc::new(Mutex::new(Box::new(slider) as Box<dyn Widget>)))
        }
        "Splitter" => {
            let mut splitter = crate::component::widget::splitter::Splitter::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(direction) = get_attr_string(component, "direction") {
                match direction.to_lowercase().as_str() {
                    "vertical" | "v" => splitter.set_direction(crate::component::widget::splitter::SplitDirection::Vertical),
                    _ => splitter.set_direction(crate::component::widget::splitter::SplitDirection::Horizontal),
                }
            }
            if let Some(ratio) = get_attr_float(component, "ratio") {
                splitter.set_split_ratio(ratio);
            }
            // M21·E7：多面板边界声明 `boundaries: "0.24,0.80"`（逗号分隔、各条中心比例）。
            // `ratio` 只能设第一条且会在 build_children 面板数变化时被均分重置，
            // 三面板及以上须走本属性——在 build_children 后按实际条数应用并刷新双击复位快照。
            let boundaries_decl = get_attr_string(component, "boundaries");
            if let Some(thickness) = get_attr_float(component, "bar-thickness") {
                splitter.bar_thickness = thickness;
            }
            if let Some(min_ratio) = get_attr_float(component, "min-ratio") {
                splitter.min_ratio = min_ratio;
            }
            if let Some(max_ratio) = get_attr_float(component, "max-ratio") {
                splitter.max_ratio = max_ratio;
            }
            // M16·③：条上折叠按钮开关（默认关，不影响既有不写该属性的页面）
            if let Some(collapsible) = get_attr_bool(component, "collapsible") {
                splitter.collapsible = collapsible;
            }
            // 样式主题化（S5）：面板底色 / 分隔条色，静态字面量显式读取（双路径铁律）
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                splitter.background_color = Some(bg);
            }
            if let Some(bar) = get_attr_color(component, "bar-color") {
                splitter.bar_color = Some(bar);
            }
            // S1 容器化：由 DSL 子节点（SplitterPanel 或隐式前两子）构建面板子件，
            // 子件不进主布局引擎，由 Splitter 内部持有并按当前面板矩形布局。
            if !component.children.is_empty() {
                splitter.build_children(&component.children);
            }
            // M21·E7：面板数确定后再应用多边界声明（set_boundaries 逐条夹取到合法区间），
            // 并同步双击复位快照——否则 default_boundaries 仍是均分值。
            if let Some(s) = boundaries_decl.as_deref() {
                let bs: Vec<f32> = s.split(',')
                    .filter_map(|t| t.trim().parse::<f32>().ok())
                    .collect();
                if !bs.is_empty() {
                    splitter.set_boundaries(&bs);
                    splitter.default_boundaries = splitter.boundaries.clone();
                }
            }

            tracing::debug!("Created Splitter: direction={:?}, ratio={}", splitter.direction, splitter.split_ratio);
            Some(Arc::new(Mutex::new(Box::new(splitter) as Box<dyn Widget>)))
        }
        "Loading" => {
            let mut loading = crate::component::widget::loading::Loading::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(size) = get_attr_string(component, "size") {
                match size.to_lowercase().as_str() {
                    "small" | "s" => loading.size = crate::component::widget::loading::LoadingSize::Small,
                    "large" | "l" => loading.size = crate::component::widget::loading::LoadingSize::Large,
                    _ => loading.size = crate::component::widget::loading::LoadingSize::Medium,
                }
            }
            if let Some(text) = get_attr_string(component, "text") {
                loading.set_text(&text);
            }
            if let Some(show_text) = get_attr_bool(component, "show-text") {
                loading.show_text = show_text;
            }
            if let Some(color) = get_attr_color(component, "color") {
                loading.set_color(color);
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                loading.background_color = Some(bg);
            }

            tracing::debug!("Created Loading at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(loading) as Box<dyn Widget>)))
        }
        "SpriteAnimation" | "SpriteAnim" => {
            let mut anim = crate::component::widget::sprite_animation::SpriteAnimation::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 帧网格参数：无论是否有 src 都读取，供占位色块按 total-frames 逐帧变化
            let cols = get_attr_float(component, "columns")
                .or(get_attr_float(component, "cols"))
                .unwrap_or(1.0) as u32;
            let rows = get_attr_float(component, "rows")
                .unwrap_or(1.0) as u32;
            let total = get_attr_float(component, "total-frames")
                .or(get_attr_float(component, "frames"))
                .unwrap_or((cols * rows) as f32) as u32;

            // 精灵图模式
            if let Some(src) = get_attr_string(component, "src") {
                anim.set_sprite_sheet(&src, cols, rows, total);
            } else {
                // 无精灵图：仍把网格/总帧数应用到动画，使占位色块能逐帧推进。
                // 否则 total_frames 保持默认 1，tick 中 next(1) >= 1 恒真、循环归 0，色块不变。
                anim.frame_columns = cols.max(1);
                anim.frame_rows = rows.max(1);
                anim.total_frames = total.max(1).min(anim.frame_columns * anim.frame_rows);
            }

            // 逐帧图片模式（逗号分隔）
            if let Some(frames) = get_attr_string(component, "frame-paths") {
                for path in frames.split(',') {
                    let path = path.trim();
                    if !path.is_empty() {
                        anim.add_frame_path(path);
                    }
                }
            }

            // 播放参数
            if let Some(fps) = get_attr_float(component, "fps") {
                anim.set_fps(fps as u32);
            }
            if let Some(loop_play) = get_attr_bool(component, "loop") {
                anim.loop_play = loop_play;
            }
            if let Some(auto_play) = get_attr_bool(component, "auto-play") {
                anim.auto_play = auto_play;
            }
            if let Some(flip_h) = get_attr_bool(component, "flip-horizontal") {
                anim.flip_horizontal = flip_h;
            }
            if let Some(flip_v) = get_attr_bool(component, "flip-vertical") {
                anim.flip_vertical = flip_v;
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                anim.background_color = Some(bg);
            }

            // 自动播放
            if anim.auto_play {
                anim.play();
            }

            tracing::debug!("Created SpriteAnimation at ({}, {}) size ({}, {}), fps={}, loop={}, frames={}",
                layout.x, layout.y, layout.width, layout.height, anim.fps, anim.loop_play, anim.total_frames);
            Some(Arc::new(Mutex::new(Box::new(anim) as Box<dyn Widget>)))
        }
        "FrameAnimation" => {
            let mut fa = crate::component::widget::frame_animation::FrameAnimation::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(running) = get_attr_bool(component, "running") {
                fa.running = running;
            }

            // 注册 @triggered 回调
            if let Some(handler) = component.attributes.get("@triggered")
                .or(component.attributes.get("@trigger"))
                .and_then(|v| match v {
                    AttrValue::String(s) => Some(s.clone()),
                    _ => None,
                }) {
                fa.on_triggered = Some(handler);
            }

            tracing::debug!("Created FrameAnimation at ({}, {}) running={}", layout.x, layout.y, fa.running);
            Some(Arc::new(Mutex::new(Box::new(fa) as Box<dyn Widget>)))
        }
        "Timer" => {
            let mut tm = crate::component::widget::timer::Timer::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 固定频率模式（毫秒），缺省 1000ms
            if let Some(interval) = get_attr_float(component, "interval") {
                tm.set_interval(interval.max(1.0) as u64);
            }
            // crontab 模式：声明即生效，**覆盖 interval**（两模式互斥，不做静默降级）
            if let Some(expr) = get_attr_string(component, "cron") {
                tm.set_cron(&expr);
                if let Some(err) = tm.cron_error() {
                    tracing::warn!("Timer 的 cron 表达式无法解析，该定时器将永不触发: {err}");
                }
            }
            if let Some(repeat) = get_attr_bool(component, "repeat") {
                tm.repeat = repeat;
            }
            // 时区偏移（分钟，东正西负）：未声明则按设备本地时区解释表达式
            if let Some(offset) = get_attr_float(component, "timezone-offset") {
                tm.set_timezone_offset(Some(offset as i32));
            }
            // 注册 @triggered 回调（与 FrameAnimation 同款，兼容 @trigger 写法）
            if let Some(handler) = component.attributes.get("@triggered")
                .or(component.attributes.get("@trigger"))
                .and_then(|v| match v {
                    AttrValue::String(s) => Some(s.clone()),
                    _ => None,
                }) {
                tm.on_triggered = Some(handler);
            }
            // `running: true` 字面量在此烤入；`running: {{flag}}` 形态取不到布尔，
            // 留待绑定回放经 `Timer::set_attr` 置位（与 FrameAnimation 同一双路径）。
            if get_attr_bool(component, "running").unwrap_or(false) {
                tm.start();
            }

            tracing::debug!("Created Timer at ({}, {}) mode={} interval={}ms cron={:?} running={}",
                layout.x, layout.y, if tm.is_cron_mode() { "cron" } else { "interval" },
                tm.interval_ms, tm.cron, tm.is_running());
            Some(Arc::new(Mutex::new(Box::new(tm) as Box<dyn Widget>)))
        }
        "PropertyAnimation" | "PropAnim" => {
            let mut pa = crate::component::widget::property_animation::PropertyAnimation::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 目标控件
            if let Some(target) = get_attr_string(component, "target") {
                pa.target = Some(target);
            }

            // M8·E1：Scene3D 实体名（仅当 property.is_entity3d() 时参与路由）
            if let Some(entity) = get_attr_string(component, "entity") {
                pa.entity = Some(entity);
            }

            // 动画属性
            if let Some(prop_str) = get_attr_string(component, "property") {
                if let Some(prop) = crate::component::widget::property_animation::AnimatableProperty::from_str(&prop_str) {
                    pa.property = prop;
                }
            }

            // from / to
            if let Some(from) = get_attr_float(component, "from") {
                pa.from = from;
            }
            if let Some(to) = get_attr_float(component, "to") {
                pa.to = to;
            }

            // duration
            if let Some(duration) = get_attr_float(component, "duration") {
                pa.duration_ms = duration as u64;
            }

            // easing
            if let Some(easing_str) = get_attr_string(component, "easing") {
                if let Some(easing) = crate::component::widget::property_animation::EasingCurve::from_str(&easing_str) {
                    pa.easing = easing;
                }
            }

            // loop / reverse / auto-start
            if let Some(looping) = get_attr_bool(component, "loop") {
                pa.looping = looping;
            }
            if let Some(reverse) = get_attr_bool(component, "reverse") {
                pa.reverse = reverse;
            }
            if let Some(auto_start) = get_attr_bool(component, "auto-start") {
                pa.auto_start = auto_start;
            }

            // @finished 回调
            if let Some(handler) = component.attributes.get("@finished")
                .and_then(|v| match v {
                    AttrValue::String(s) => Some(s.clone()),
                    _ => None,
                }) {
                pa.on_finished = Some(handler);
            }

            // 自动开始
            if pa.auto_start {
                pa.start();
            }

            tracing::debug!("Created PropertyAnimation target={:?} property={:?} from={} to={} duration={}ms",
                pa.target, pa.property, pa.from, pa.to, pa.duration_ms);
            Some(Arc::new(Mutex::new(Box::new(pa) as Box<dyn Widget>)))
        }
        "PathAnimation" => {
            // M10·档1：解析路径源
            let path_str = get_attr_string(component, "path");
            let preset_str = get_attr_string(component, "path-preset");
            let path_source = match (&path_str, &preset_str) {
                (Some(_), _) => crate::component::widget::path_geom::PathSource::SvgPath(path_str.unwrap()),
                (None, Some(p)) => {
                    match crate::component::widget::path_geom::parse_path_attr(None, Some(&AttrValue::String(p.clone()))) {
                        Ok(ps) => ps,
                        Err(_) => crate::component::widget::path_geom::PathSource::SvgPath("M 0,0 L 100,0".to_string()),
                    }
                }
                (None, None) => crate::component::widget::path_geom::PathSource::SvgPath("M 0,0 L 100,0".to_string()),
            };

            let mut pa = crate::component::widget::path_animation::PathAnimation::new(path_source);

            if let Some(target) = get_attr_string(component, "target") {
                pa.target = Some(target);
            }
            if let Some(duration) = get_attr_float(component, "duration") {
                pa.duration_ms = duration as u64;
            }
            if let Some(easing_str) = get_attr_string(component, "easing") {
                if let Some(easing) = crate::component::widget::property_animation::EasingCurve::from_str(&easing_str) {
                    pa.easing = easing;
                }
            }
            if let Some(rot) = get_attr_bool(component, "rotate-along") {
                pa.rotate_along = rot;
            }
            if let Some(repeat) = get_attr_bool(component, "repeat") {
                pa.looping = repeat;
            }
            if let Some(auto_start) = get_attr_bool(component, "auto-start") {
                pa.auto_start = auto_start;
            }
            if let Some(handler) = component.attributes.get("@finished")
                .and_then(|v| match v {
                    AttrValue::String(s) => Some(s.clone()),
                    _ => None,
                }) {
                pa.on_finished = Some(handler);
            }
            if pa.auto_start {
                pa.start();
            }

            tracing::debug!("Created PathAnimation target={:?} duration={}ms rotate_along={}",
                pa.target, pa.duration_ms, pa.rotate_along);
            Some(Arc::new(Mutex::new(Box::new(pa) as Box<dyn Widget>)))
        }
        "PathLayout" => {
            // M10·档2：解析路径源
            let path_str = get_attr_string(component, "path");
            let preset_str = get_attr_string(component, "path-preset");
            let path_source = match (&path_str, &preset_str) {
                (Some(_), _) => crate::component::widget::path_geom::PathSource::SvgPath(path_str.unwrap()),
                (None, Some(p)) => {
                    match crate::component::widget::path_geom::parse_path_attr(None, Some(&AttrValue::String(p.clone()))) {
                        Ok(ps) => ps,
                        Err(_) => crate::component::widget::path_geom::PathSource::SvgPath("M 0,0 L 100,0".to_string()),
                    }
                }
                (None, None) => crate::component::widget::path_geom::PathSource::SvgPath("M 0,0 L 100,0".to_string()),
            };

            let mut pl = crate::component::widget::path_layout::PathLayout::new(
                layout.x, layout.y, layout.width, layout.height, path_source
            );

            if let Some(dist_str) = get_attr_string(component, "distribute") {
                pl.distribute = match dist_str.as_str() {
                    "spacing" => crate::component::widget::path_geom::DistributeMode::Spacing,
                    _ => crate::component::widget::path_geom::DistributeMode::Uniform,
                };
            }
            if let Some(off) = get_attr_float(component, "offset") {
                pl.offset = off;
            }
            if let Some(rot) = get_attr_bool(component, "rotate-along") {
                pl.rotate_along = rot;
            }
            if let Some(sp) = get_attr_float(component, "spacing") {
                pl.spacing = sp;
            }

            tracing::debug!("Created PathLayout at ({}, {}) size ({}, {})",
                pl.x, pl.y, pl.width, pl.height);
            Some(Arc::new(Mutex::new(Box::new(pl) as Box<dyn Widget>)))
        }
        "SwipeLayout" => {
            // M10·档3：滑动操作容器
            let mut sl = crate::component::widget::swipe_layout::SwipeLayout::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(ih) = get_attr_float(component, "item-height") {
                sl.item_height = ih;
            }
            if let Some(aw) = get_attr_float(component, "action-width") {
                sl.action_width = aw;
            }
            // 解析子组件中的 Label/内容行
            for child in &component.children {
                if child.tag == "Label" {
                    if let Some(AttrValue::String(text)) = child.attributes.get("text") {
                        sl.item_labels.push(text.clone());
                    }
                }
                // 动作按钮（简化解析：Button 子件视为动作项）
                if child.tag == "Button" {
                    let label = match child.attributes.get("text") {
                        Some(AttrValue::String(s)) => s.clone(),
                        _ => String::new(),
                    };
                    let handler = match child.attributes.get("@click") {
                        Some(AttrValue::String(s)) => Some(s.clone()),
                        _ => None,
                    };
                    sl.trailing_actions.push(crate::component::widget::swipe_layout::ActionItem {
                        label,
                        click_handler: handler,
                        background_color: None,
                    });
                }
            }
            sl.ensure_offsets_capacity();

            tracing::debug!("Created SwipeLayout at ({}, {}) size ({}, {}) items={}",
                sl.x, sl.y, sl.width, sl.height, sl.item_labels.len());
            Some(Arc::new(Mutex::new(Box::new(sl) as Box<dyn Widget>)))
        }
        "BehaviorAnimation" => {
            // M10·档4：行为联动动画（非可视）
            let mut ba = crate::component::widget::behavior_animation::BehaviorAnimation::new();
            if let Some(src) = get_attr_string(component, "source") {
                ba.source = Some(src);
            }
            if let Some(sp) = get_attr_string(component, "source-property") {
                if let Some(p) = crate::component::widget::behavior_animation::SourceProperty::from_str(&sp) {
                    ba.source_property = p;
                }
            }
            if let Some(rng) = get_attr_string(component, "source-range") {
                if let Some(r) = crate::component::widget::behavior_animation::BehaviorAnimation::parse_range(&rng) {
                    ba.source_range = r;
                }
            }
            if let Some(tgt) = get_attr_string(component, "target") {
                ba.target = Some(tgt);
            }
            if let Some(tp) = get_attr_string(component, "target-property") {
                if let Some(p) = crate::component::widget::behavior_animation::TargetProperty::from_str(&tp) {
                    ba.target_property = p;
                }
            }
            if let Some(rng) = get_attr_string(component, "target-range") {
                if let Some(r) = crate::component::widget::behavior_animation::BehaviorAnimation::parse_range(&rng) {
                    ba.target_range = r;
                }
            }
            if let Some(curve_str) = get_attr_string(component, "curve") {
                if let Some(c) = crate::component::widget::property_animation::EasingCurve::from_str(&curve_str) {
                    ba.curve = c;
                }
            }

            tracing::debug!("Created BehaviorAnimation source={:?}({:?}) target={:?}({:?})",
                ba.source, ba.source_property, ba.target, ba.target_property);
            Some(Arc::new(Mutex::new(Box::new(ba) as Box<dyn Widget>)))
        }
        "Progress" | "ProgressBar" => {
            let mut progress = crate::component::widget::progress::Progress::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(min) = get_attr_float(component, "min") {
                if let Some(max) = get_attr_float(component, "max") {
                    progress.set_range(min, max);
                }
            }
            if let Some(value) = get_attr_float(component, "value") {
                progress.set_value(value);
            }
            if let Some(show_percentage) = get_attr_bool(component, "show-percentage") {
                progress.show_percentage = show_percentage;
            }
            if let Some(indeterminate) = get_attr_bool(component, "indeterminate") {
                progress.indeterminate = indeterminate;
            }
            if let Some(direction) = get_attr_string(component, "orientation") {
                match direction.to_lowercase().as_str() {
                    "vertical" | "v" => progress.orientation = crate::component::widget::common::LayoutDirection::Vertical,
                    _ => progress.orientation = crate::component::widget::common::LayoutDirection::Horizontal,
                }
            }
            if let Some(status) = get_attr_string(component, "status") {
                match status.to_lowercase().as_str() {
                    "success" => progress.status = crate::component::widget::progress::ProgressStatus::Success,
                    "warning" => progress.status = crate::component::widget::progress::ProgressStatus::Warning,
                    "error" => progress.status = crate::component::widget::progress::ProgressStatus::Error,
                    _ => progress.status = crate::component::widget::progress::ProgressStatus::Normal,
                }
            }
            if let Some(color) = get_attr_color(component, "fill-color") {
                progress.fill_color = Some(color);
            }
            if let Some(color) = get_attr_color(component, "track-color") {
                progress.track_color = Some(color);
            }
            if let Some(thickness) = get_attr_float(component, "bar-thickness") {
                progress.bar_thickness = thickness;
            }
            // 圆角半径（倒角）：值不超过条形厚度一半，渲染时自动收敛
            if let Some(radius) = get_attr_float(component, "border-radius") {
                progress.border_radius = radius;
            }
            // 百分比文字位置：start / center / end（默认 center）
            if let Some(pos) = get_attr_string(component, "text-position") {
                progress.text_position = pos.to_lowercase();
            }

            tracing::debug!("Created Progress at ({}, {}) size ({}, {}), value={}, range=[{}, {}]",
                layout.x, layout.y, layout.width, layout.height, progress.value, progress.min_value, progress.max_value);
            Some(Arc::new(Mutex::new(Box::new(progress) as Box<dyn Widget>)))
        }
        "Notification" => {
            let mut notification = crate::component::widget::notification::Notification::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(title) = get_attr_string(component, "title") {
                notification.title = title;
            }
            if let Some(message) = get_attr_string(component, "message") {
                notification.message = message;
            }
            if let Some(msg_type) = get_attr_string(component, "type") {
                notification.message_type = match msg_type.to_lowercase().as_str() {
                    "warning" | "warn" => crate::component::widget::common::MessageType::Warning,
                    "error" | "err" => crate::component::widget::common::MessageType::Error,
                    "success" | "ok" => crate::component::widget::common::MessageType::Success,
                    _ => crate::component::widget::common::MessageType::Info,
                };
            }
            if let Some(duration) = get_attr_float(component, "duration") {
                notification.duration_ms = duration as u64;
            }
            if let Some(position) = get_attr_string(component, "position") {
                notification.position = match position.to_lowercase().as_str() {
                    "top-right" | "tr" => crate::component::widget::notification::NotificationPosition::TopRight,
                    "bottom-right" | "br" => crate::component::widget::notification::NotificationPosition::BottomRight,
                    "top-left" | "tl" => crate::component::widget::notification::NotificationPosition::TopLeft,
                    "bottom-left" | "bl" => crate::component::widget::notification::NotificationPosition::BottomLeft,
                    "top-center" | "tc" => crate::component::widget::notification::NotificationPosition::TopCenter,
                    "bottom-center" | "bc" => crate::component::widget::notification::NotificationPosition::BottomCenter,
                    _ => crate::component::widget::notification::NotificationPosition::TopRight,
                };
            }
            if let Some(show_close) = get_attr_bool(component, "show-close") {
                notification.show_close_button = show_close;
            }
            if let Some(visible) = get_attr_bool(component, "visible") {
                notification.is_visible = visible;
            }

            tracing::debug!("Created Notification at ({}, {}) size ({}, {}), type={:?}, duration={}ms",
                layout.x, layout.y, layout.width, layout.height, notification.message_type, notification.duration_ms);
            Some(Arc::new(Mutex::new(Box::new(notification) as Box<dyn Widget>)))
        }
        "Divider" => {
            let mut divider = crate::component::widget::divider::Divider::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(direction) = get_attr_string(component, "orientation") {
                match direction.to_lowercase().as_str() {
                    "vertical" | "v" => divider.set_orientation(crate::component::widget::common::LayoutDirection::Vertical),
                    _ => divider.set_orientation(crate::component::widget::common::LayoutDirection::Horizontal),
                }
            }
            if let Some(style) = get_attr_string(component, "style") {
                match style.to_lowercase().as_str() {
                    "dashed" => divider.set_style(crate::component::widget::divider::DividerStyle::Dashed),
                    "dotted" => divider.set_style(crate::component::widget::divider::DividerStyle::Dotted),
                    _ => divider.set_style(crate::component::widget::divider::DividerStyle::Solid),
                }
            }
            if let Some(color) = get_attr_color(component, "color") {
                divider.set_color(color);
            }
            if let Some(thickness) = get_attr_float(component, "thickness") {
                divider.set_thickness(thickness);
            }
            if let Some(margin) = get_attr_float(component, "margin") {
                divider.set_margin(margin);
            }
            if let Some(text) = get_attr_string(component, "text") {
                divider.set_text(&text);
            }
            // 文字水平位置（left/center/right，默认 center）与距近端偏距
            if let Some(align) = get_attr_string(component, "text-align") {
                divider.set_text_align(&align);
            }
            if let Some(offset) = get_attr_float(component, "text-offset") {
                divider.set_text_offset(offset);
            }
            // 文字字号与颜色（与线条 color 独立），DSL 两条路径口径一致
            if let Some(font_size) = get_attr_float(component, "font-size") {
                divider.set_font_size(font_size);
            }
            if let Some(text_color) = get_attr_color(component, "text-color") {
                divider.set_text_color(text_color);
            }

            tracing::debug!("Created Divider at ({}, {}) size ({}, {}), orientation={:?}",
                layout.x, layout.y, layout.width, layout.height, divider.orientation);
            Some(Arc::new(Mutex::new(Box::new(divider) as Box<dyn Widget>)))
        }
        "Code" => {
            let mut code = crate::component::widget::code::Code::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(text) = get_attr_string(component, "text")
                .or_else(|| get_attr_string(component, "value"))
                .or_else(|| get_attr_string(component, "code"))
            {
                code.set_text(&text);
            }
            if let Some(lang) = get_attr_string(component, "language")
                .or_else(|| get_attr_string(component, "lang"))
            {
                code.set_language(crate::component::widget::code::CodeLang::from_str(&lang));
            }
            if let Some(fs) = get_attr_float(component, "font-size") {
                code.font_size = fs;
            }
            if let Some(lh) = get_attr_float(component, "line-height") {
                code.line_height = lh;
            }
            if let Some(ts) = get_attr_float(component, "tab-size") {
                code.tab_size = (ts as usize).max(1);
            }
            if let Some(v) = get_attr_bool(component, "show-line-numbers") {
                code.show_line_numbers = v;
            }
            if let Some(v) = get_attr_bool(component, "readonly")
                .or_else(|| get_attr_bool(component, "read-only"))
            {
                code.readonly = v;
            }
            if let Some(fam) = get_attr_string(component, "font-family") {
                code.font_family = fam;
            }
            if let Some(c) = get_attr_color(component, "background-color") {
                code.bg = c;
            }
            if let Some(c) = get_attr_color(component, "color") {
                code.fg = c;
            }
            if let Some(c) = get_attr_color(component, "keyword-color") {
                code.keyword_color = c;
            }
            if let Some(c) = get_attr_color(component, "string-color") {
                code.string_color = c;
            }
            if let Some(c) = get_attr_color(component, "comment-color") {
                code.comment_color = c;
            }
            if let Some(c) = get_attr_color(component, "number-color") {
                code.number_color = c;
            }
            if let Some(c) = get_attr_color(component, "type-color") {
                code.type_color = c;
            }
            if let Some(c) = get_attr_color(component, "func-color") {
                code.func_color = c;
            }
            // M21·E7：当前行底色与选区底色此前仅 `pub` 字段、DSL 写了被忽略——补齐双路径可读。
            if let Some(c) = get_attr_color(component, "current-line-color") {
                code.current_line_color = c;
            }
            if let Some(c) = get_attr_color(component, "selection-color") {
                code.selection_color = c;
            }
            if let Some(c) = get_attr_color(component, "gutter-background-color") {
                code.gutter_bg = c;
            }
            if let Some(c) = get_attr_color(component, "gutter-color") {
                code.gutter_fg = c;
            }
            if let Some(b) = get_attr_bool(component, "word-wrap") {
                code.word_wrap = b;
            }
            tracing::debug!("Created Code lang={:?} size ({}, {})", code.lang, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(code) as Box<dyn Widget>)))
        }
        "Tooltip" => {
            let mut tooltip = crate::component::widget::tooltip::Tooltip::new();
            tooltip.x = layout.x;
            tooltip.y = layout.y;
            tooltip.target_width = layout.width;
            tooltip.target_height = layout.height;

            if let Some(text) = get_attr_string(component, "text") {
                tooltip.text = text;
            }
            if let Some(direction) = get_attr_string(component, "direction") {
                tooltip.direction = crate::component::widget::tooltip::TooltipDirection::from_str(&direction);
            }
            if let Some(delay) = get_attr_float(component, "delay") {
                tooltip.delay_ms = delay as u64;
            }
            if let Some(gap) = get_attr_float(component, "gap") {
                tooltip.gap = gap;
            }
            if let Some(max_width) = get_attr_float(component, "max-width") {
                tooltip.max_width = max_width;
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                tooltip.font_size = font_size;
            }
            // 气泡本体样式：此前工厂臂只读了 text/direction/delay/gap/max-width/font-size，
            // 背景/边框/文字/箭头/圆角/字重全部写死，DSL 一个都配不上。
            if let Some(c) = get_attr_color(component, "bg-color") {
                tooltip.bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "border-color") {
                tooltip.border_color = c;
            }
            if let Some(c) = get_attr_color(component, "text-color") {
                tooltip.text_color = c;
            }
            // arrow-color 不写则保持 None，渲染时跟随 bg-color（见 Tooltip::plan）
            if let Some(c) = get_attr_color(component, "arrow-color") {
                tooltip.arrow_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "border-width") {
                tooltip.border_width = w.max(0.0);
            }
            if let Some(r) = get_attr_float(component, "border-radius") {
                tooltip.border_radius = r.max(0.0);
            }
            if let Some(a) = get_attr_float(component, "arrow-size") {
                tooltip.arrow_size = a.max(0.0);
            }
            // 布尔量双读：兼容词法 Bool 与字符串写法（与 DatePicker 的 range 同款）
            if let Some(s) = get_attr_string(component, "show-arrow") {
                tooltip.show_arrow = !(s == "false" || s == "0");
            } else if let Some(b) = get_attr_bool(component, "show-arrow") {
                tooltip.show_arrow = b;
            }
            if let Some(f) = get_attr_string(component, "font-family") {
                tooltip.font_family = f;
            }
            if let Some(w) = get_attr_string(component, "font-weight") {
                tooltip.font_weight = crate::component::widget::tooltip::parse_font_weight(&w);
            }
            if let Some(p) = get_attr_float(component, "padding-h") {
                tooltip.padding_h = p.max(0.0);
            }
            if let Some(p) = get_attr_float(component, "padding-v") {
                tooltip.padding_v = p.max(0.0);
            }
            // 可见目标框：设置 background-color 后把悬停锚点区域画出来（否则不可见用户不知在哪悬停）
            if let Some(bg) = get_attr_color(component, "background-color") {
                tooltip.target_bg_color = Some(bg);
            }
            if let Some(tt) = get_attr_string(component, "target-text") {
                tooltip.target_text = tt;
            }
            if let Some(tc) = get_attr_color(component, "target-text-color") {
                tooltip.target_text_color = tc;
            }

            tracing::debug!("Created Tooltip at ({}, {}) size ({}, {}), direction={:?}",
                layout.x, layout.y, layout.width, layout.height, tooltip.direction);
            Some(Arc::new(Mutex::new(Box::new(tooltip) as Box<dyn Widget>)))
        }
        "Calendar" => {
            let mut calendar = crate::component::widget::calendar::Calendar::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(year) = get_attr_float(component, "year") {
                calendar.year = year as i32;
            }
            if let Some(month) = get_attr_float(component, "month") {
                calendar.month = month as u32;
            }
            if let Some(day) = get_attr_float(component, "selected-day") {
                calendar.selected_day = Some(day as u32);
            }
            if let Some(first_day) = get_attr_float(component, "first-day-of-week") {
                calendar.first_day_of_week = first_day as u32;
            }
            // 清除能力（DSL `clearable: true`，opt-in）：与 DatePicker 的 range 同款双读法，
            // 同时兼容词法 Bool 与字符串写法，不写则保持默认关闭
            if let Some(c) = get_attr_string(component, "clearable") {
                calendar.clearable = c == "true" || c == "1";
            } else if matches!(component.attributes.get("clearable"), Some(AttrValue::Bool(true))) {
                calendar.clearable = true;
            }

            tracing::debug!("Created Calendar at ({}, {}) size ({}, {}), year={}, month={}",
                layout.x, layout.y, layout.width, layout.height, calendar.year, calendar.month);
            Some(Arc::new(Mutex::new(Box::new(calendar) as Box<dyn Widget>)))
        }
        "Carousel" => {
            let mut carousel = crate::component::widget::carousel::Carousel::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(autoplay) = get_attr_bool(component, "autoplay") {
                carousel.set_autoplay(autoplay);
            }
            if let Some(interval) = get_attr_float(component, "interval") {
                carousel.set_autoplay_interval(interval as u64);
            }

            // 从子节点解析 CarouselItem
            for child in &component.children {
                if child.tag == "CarouselItem" {
                    let content = get_attr_string(child, "content")
                        .or_else(|| get_attr_string(child, "text"))
                        .unwrap_or_default();
                    // 带 image/src 的项渲染为图片幻灯片，否则为纯文本幻灯片
                    if let Some(src) = get_attr_string(child, "image")
                        .or_else(|| get_attr_string(child, "src")) {
                        carousel.add_image_item(&content, &src);
                    } else {
                        carousel.add_item(&content);
                    }
                }
            }

            tracing::debug!("Created Carousel with {} items", carousel.get_item_count());
            Some(Arc::new(Mutex::new(Box::new(carousel) as Box<dyn Widget>)))
        }
        "DatePicker" => {
            let mut datepicker = crate::component::widget::date_picker::DatePicker::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(year) = get_attr_float(component, "year") {
                datepicker.year = year as i32;
            }
            if let Some(month) = get_attr_float(component, "month") {
                datepicker.month = month as u32;
            }
            if let Some(day) = get_attr_float(component, "day") {
                datepicker.selected_day = Some(day as u32);
                datepicker.display_text = format!("{}-{:02}-{:02}", datepicker.year, datepicker.month, day as u32);
            }
            // 日历面板初始浏览月份与选中/声明日期对齐
            datepicker.view_year = datepicker.year;
            datepicker.view_month = datepicker.month;
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                datepicker.placeholder = placeholder;
            }
            // 范围（开始/结束）选择模式
            if let Some(r) = get_attr_string(component, "range") {
                datepicker.range = r == "true" || r == "1";
            } else if matches!(component.attributes.get("range"), Some(AttrValue::Bool(true))) {
                datepicker.range = true;
            }
            // 清除能力（DSL `clearable: true`，opt-in，与 Input/Select 同语义）
            if let Some(c) = get_attr_string(component, "clearable") {
                datepicker.clearable = c == "true" || c == "1";
            } else if matches!(component.attributes.get("clearable"), Some(AttrValue::Bool(true))) {
                datepicker.clearable = true;
            }

            tracing::debug!("Created DatePicker at ({}, {})", layout.x, layout.y);
            Some(Arc::new(Mutex::new(Box::new(datepicker) as Box<dyn Widget>)))
        }
        "ColorPicker" => {
            let mut cp = crate::component::widget::color_picker::ColorPicker::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 初始颜色：value/color 属性（#RGB / #RRGGBB / #RRGGBBAA）
            if let Some(hex) = get_attr_string(component, "value")
                .or_else(|| get_attr_string(component, "color")) {
                cp.set_hex(&hex);
            }
            if let Some(sa) = get_attr_string(component, "show-alpha")
                .or_else(|| get_attr_string(component, "showAlpha")) {
                cp.show_alpha = !(sa == "false" || sa == "0");
            }
            if let Some(fmt) = get_attr_string(component, "format") {
                cp.format = match fmt.to_lowercase().as_str() {
                    "hsb" => crate::component::widget::color_picker::CpFormat::Hsb,
                    "rgb" => crate::component::widget::color_picker::CpFormat::Rgb,
                    _ => crate::component::widget::color_picker::CpFormat::Hex,
                };
            }

            tracing::debug!("Created ColorPicker at ({}, {})", layout.x, layout.y);
            Some(Arc::new(Mutex::new(Box::new(cp) as Box<dyn Widget>)))
        }
        "Cascader" => {
            let mut cascader = crate::component::widget::cascader::Cascader::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 占位文本与初始选中路径（"v1/v2/v3" 按 value 或 label 匹配；
            // 走 set_attr：数据绑定未到达时挂起 pending_path，set_nodes 后自动应用）
            if let Some(ph) = get_attr_string(component, "placeholder") {
                cascader.placeholder = ph;
            }
            if let Some(v) = get_attr_string(component, "value") {
                cascader.set_attr("value", &v);
            }

            tracing::debug!("Created Cascader at ({}, {})", layout.x, layout.y);
            Some(Arc::new(Mutex::new(Box::new(cascader) as Box<dyn Widget>)))
        }
        "TreeSelect" => {
            let mut ts = crate::component::widget::tree_select::TreeSelect::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(ph) = get_attr_string(component, "placeholder") {
                ts.placeholder = ph;
            }
            // 初始选中集（"," 连接的叶子 value；数据绑定未到达时挂起 pending_value，set_nodes 后自动应用）
            if let Some(v) = get_attr_string(component, "value") {
                ts.set_attr("value", &v);
            }
            if let Some(r) = get_attr_float(component, "border-radius") {
                ts.border_radius = r;
            }
            tracing::debug!("Created TreeSelect at ({}, {})", layout.x, layout.y);
            Some(Arc::new(Mutex::new(Box::new(ts) as Box<dyn Widget>)))
        }
        "Collapse" => {
            let mut collapse = crate::component::widget::collapse::Collapse::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(mode) = get_attr_string(component, "mode") {
                collapse.set_mode(crate::component::widget::collapse::CollapseMode::from_str(&mode));
            }
            if let Some(header_height) = get_attr_float(component, "header-height") {
                collapse.set_header_height(header_height);
            }
            // 内容几何：与布局侧（locate / ScrollView 自然高度）的取值口径保持一致，
            // 否则两侧各按自己的默认值估算，容器高度会对不上组件实际绘制范围。
            if let Some(v) = get_attr_float(component, "content-line-height") {
                collapse.set_content_line_height(v);
            }
            if let Some(v) = get_attr_float(component, "content-padding") {
                collapse.set_content_padding(v);
            }
            if let Some(c) = get_attr_color(component, "background-color") {
                collapse.bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-color") {
                collapse.header_bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-text-color") {
                collapse.header_text_color = c;
            }
            if let Some(c) = get_attr_color(component, "content-color") {
                collapse.content_bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "text-color") {
                collapse.content_text_color = c;
            }
            if let Some(c) = get_attr_color(component, "border-color") {
                collapse.border_color = c;
            }
            if let Some(c) = get_attr_color(component, "arrow-color") {
                collapse.arrow_color = c;
            }
            // 悬停 / 禁用两态的头底与文字色：与常态同样开放给 DSL，否则整套配色只能覆盖常态，
            // 鼠标一移上去就跳回内置深色常量（浅色主题面板尤其明显）。
            if let Some(c) = get_attr_color(component, "header-hover-color") {
                collapse.header_hover_bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-hover-text-color") {
                collapse.header_hover_text_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-disabled-color") {
                collapse.header_disabled_bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-disabled-text-color") {
                collapse.header_disabled_text_color = c;
            }

            // 解析子组件作为面板项
            for child in &component.children {
                if child.tag == "CollapseItem" || child.tag == "Item" {
                    let title = child.attributes.get("title")
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    let content = child.attributes.get("content")
                        .or(child.attributes.get("text"))
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    let expanded = child.attributes.get("expanded")
                        .and_then(|v| match v {
                            AttrValue::Bool(b) => Some(*b),
                            AttrValue::String(s) => Some(s == "true"),
                            _ => None,
                        })
                        .unwrap_or(false);
                    let disabled = child.attributes.get("disabled")
                        .and_then(|v| match v {
                            AttrValue::Bool(b) => Some(*b),
                            AttrValue::String(s) => Some(s == "true"),
                            _ => None,
                        })
                        .unwrap_or(false);

                    collapse.items.push(crate::component::widget::collapse::CollapseItem {
                        title,
                        content,
                        is_expanded: expanded,
                        disabled,
                    });
                }
            }

            tracing::debug!("Created Collapse at ({}, {}) size ({}, {}), items={}, mode={:?}",
                layout.x, layout.y, layout.width, layout.height, collapse.items.len(), collapse.mode);
            Some(Arc::new(Mutex::new(Box::new(collapse) as Box<dyn Widget>)))
        }
        "VLayout" => {
            let mut layout = crate::component::widget::layout::Layout::new(
                crate::component::widget::layout::LayoutType::VLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created VLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
        }
        "HLayout" => {
            let mut layout = crate::component::widget::layout::Layout::new(
                crate::component::widget::layout::LayoutType::HLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created HLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
        }
        "BoxLayout" => {
            let mut layout = crate::component::widget::layout::Layout::new(
                crate::component::widget::layout::LayoutType::BoxLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created BoxLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
        }
        "GridLayout" => {
            let mut layout = crate::component::widget::layout::Layout::new(
                crate::component::widget::layout::LayoutType::GridLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created GridLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
        }
        "FrameLayout" => {
            let mut layout = crate::component::widget::layout::Layout::new(
                crate::component::widget::layout::LayoutType::FrameLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created FrameLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
        }
        "StackLayout" => {
            // M29·G4 叠放容器：与 BoxLayout/FrameLayout 同族，自身仅绘背景/边框/阴影；
            // 子件由框架主递归按需创建（非当前页已在构建期 fold 成 hidden，不进入本递归）。
            let mut layout = crate::component::widget::layout::Layout::new(
                crate::component::widget::layout::LayoutType::StackLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created StackLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
        }
        "CheckBox" => {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let checked = get_attr_bool(component, "checked").unwrap_or(false);
            let font_size = get_attr_float(component, "font-size").unwrap_or(16.0);
            let font_family = get_attr_string(component, "font-family").unwrap_or_else(|| "微软雅黑".to_string());
            let font_weight = get_attr_string(component, "font-weight").unwrap_or_else(|| "normal".to_string());
            let size_str = get_attr_string(component, "size").unwrap_or_else(|| "medium".to_string());
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            let disabled = get_attr_bool(component, "disabled").unwrap_or(false);
            
            let mut checkbox = crate::component::widget::check_box::CheckBox::with_size(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            checkbox.checked = checked;
            checkbox.font_size = font_size;
            checkbox.font_family = font_family;
            checkbox.font_weight = font_weight;
            checkbox.size = crate::component::widget::check_box::CheckBoxSize::from_str(&size_str);
            checkbox.border_width = border_width;
            checkbox.border_color = border_color;
            checkbox.border_radius = border_radius.unwrap_or(0.0);
            checkbox.is_disabled = disabled;
            if let Some(c) = get_attr_string(component, "color") {
                checkbox.color = Some(c);
            }
            
            tracing::debug!("Created CheckBox: text={}, checked={}, font_size={}, size={}, disabled={}, border_width={:?}, border_radius={}",
                text, checked, font_size, size_str, disabled, border_width, checkbox.border_radius);
            Some(Arc::new(Mutex::new(Box::new(checkbox) as Box<dyn Widget>)))
        }
        "Switch" => {
            let checked = get_attr_bool(component, "checked").unwrap_or(false);

            let mut switch = crate::component::widget::switch::Switch::new(
                layout.x, layout.y, layout.width, layout.height
            );
            switch.checked = checked;

            if let Some(color_str) = get_attr_string(component, "color") {
                if let Some(color) = parse_color(&color_str) {
                    switch.active_color = Some(color);
                }
            }
            // 关态轨道色 / 标签文字色
            if let Some(color) = get_attr_color(component, "inactive-color") {
                switch.inactive_color = Some(color);
            }
            if let Some(color) = get_attr_color(component, "text-color") {
                switch.text_color = Some(color);
            }
            // 两侧标签文字（开态右、关态左，随状态只显示一侧；开 inline-text 则画在胶囊内部）
            if let Some(t) = get_attr_string(component, "active-text") {
                switch.set_active_text(&t);
            }
            if let Some(t) = get_attr_string(component, "inactive-text") {
                switch.set_inactive_text(&t);
            }
            // 内联文字模式：同一对 active/inactive-text 改画在胶囊**内部**、与滑块分居两侧
            // （`inline-prompt` 为 Element 风格别名）。
            if let Some(inline) = get_attr_bool(component, "inline-text")
                .or_else(|| get_attr_bool(component, "inline-prompt")) {
                switch.inline_text = inline;
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                switch.font_size = font_size;
            }
            // 自适应宽度：`width` 缺省或写 `wrap_content` 时，内联胶囊按文字实测宽度撑开
            // （布局侧的估算只保证兄弟件不重叠，最终以渲染实测为准，避免估算偏差导致误截断）。
            switch.auto_width = matches!(
                component.attributes.get("width"),
                None | Some(AttrValue::WrapContent)
            );
            // 两侧外部标签图片（需解码，走带加载的 setter）
            if let Some(p) = get_attr_string(component, "active-image") {
                switch.set_active_image(&p);
            }
            if let Some(p) = get_attr_string(component, "inactive-image") {
                switch.set_inactive_image(&p);
            }

            tracing::debug!("Created Switch: checked={}, color={:?}", checked, switch.active_color);
            Some(Arc::new(Mutex::new(Box::new(switch) as Box<dyn Widget>)))
        }
        "Select" => {
            let mut select = crate::component::widget::select::Select::new(
                layout.x, layout.y, layout.width, layout.height
            );
            
            let mut options: Vec<crate::component::widget::select::SelectOption> = Vec::new();
            for child in &component.children {
                if child.tag.to_lowercase() == "option" {
                    let label = get_attr_string(child, "label")
                        .or_else(|| get_attr_string(child, "text"))
                        .or_else(|| get_attr_string(child, "value"))
                        .unwrap_or_default();
                    let value = get_attr_string(child, "value")
                        .or_else(|| get_attr_string(child, "key"))
                        .unwrap_or_else(|| label.clone());
                    // 逐项可用性：`Option { label: "二线" disabled: true }` 即不可选（灰显、点不动）
                    let disabled = get_attr_bool(child, "disabled").unwrap_or(false);
                    
                    if !label.is_empty() {
                        options.push(crate::component::widget::select::SelectOption::with_disabled(&label, &value, disabled));
                        tracing::debug!("Added option: label={}, value={}, disabled={}", label, value, disabled);
                    }
                }
            }
            select.set_options(options);

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                select.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                select.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                select.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                select.border_radius = border_radius;
            }
            // placeholder / font-size 是字面量属性，不经运行期绑定回填，必须在此显式读取：
            // 否则可搜索 Select 展开后搜索框只会显示内置默认「搜索...」，多选空态也只
            // 显示默认「请选择」，与 DSL 声明的文案不符。
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                select.placeholder = placeholder;
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                select.font_size = font_size;
            }
            // 多选 chip 字号：缺省由组件按 `font-size - 2` 推导（比正文小一号），
            // 写了 `chip-font-size` 则以声明值为准。
            if let Some(chip_font_size) = get_attr_float(component, "chip-font-size") {
                select.chip_font_size = Some(chip_font_size);
            }
            if let Some(filterable) = get_attr_bool(component, "filterable")
                .or_else(|| get_attr_bool(component, "searchable")) {
                select.is_filterable = filterable;
            }
            if let Some(multiple) = get_attr_bool(component, "multiple") {
                select.is_multiple = multiple;
            }
            // clearable：多选已选项的整体清除按钮 + chip 上的单个 ×（默认关，需显式声明）
            if let Some(clearable) = get_attr_bool(component, "clearable") {
                select.is_clearable = clearable;
            }
            // disabled：整个控件禁用（点了不开下拉、不聚焦），与 Input/CheckBox 同语义
            if let Some(disabled) = get_attr_bool(component, "disabled") {
                select.is_disabled = disabled;
            }

            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    select.hover_bg_color = Some(color.clone());
                }
            }
            
            tracing::debug!("Created Select at ({}, {}) size ({}, {}) with {} options", 
                layout.x, layout.y, layout.width, layout.height, select.options.len());
            Some(Arc::new(Mutex::new(Box::new(select) as Box<dyn Widget>)))
        }
        "Repeater" => {
            // 重复器（类 QML Repeater）：非可视化容器，自身不绘制、不把子节点建成 widget。
            // 委托模板 = 其直接子节点整体快照（保留原始 {{字段}} 未烘值形态），交
            // WidgetFactory 在数据到达后克隆、烘值、注入父布局容器并重排。
            let mut repeater = crate::component::widget::repeater::Repeater::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(id) = get_attr_string(component, "id") {
                repeater.id = id;
            }
            // 数据源属性名：model 与 data 二者之一，取到哪个记哪个（值以 Interpolation 承载）。
            for key in ["model", "data"] {
                if let Some(AttrValue::Interpolation(field)) = component.attributes.get(key) {
                    repeater.model_field = Some(field.clone());
                    break;
                }
            }
            repeater.set_delegate_templates(component.children.clone());
            tracing::debug!("Created Repeater anchor at ({}, {}) with {} delegate nodes",
                layout.x, layout.y, repeater.delegate_templates.len());
            Some(Arc::new(Mutex::new(Box::new(repeater) as Box<dyn Widget>)))
        }
        "List" => {
            let mut list = crate::component::widget::list::List::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 字符串 id：供 WidgetFactory::with_list_by_id 命令式定位（如按索引高亮选中项）
            if let Some(id) = get_attr_string(component, "id") {
                list.id = id;
            }

            if let Some(item_count) = get_attr_float(component, "item-count") {
                list.set_item_count(item_count as usize);
            } else if let Some(item_count) = get_attr_float(component, "count") {
                list.set_item_count(item_count as usize);
            }

            if let Some(item_height) = get_attr_float(component, "item-height") {
                list.item_height = item_height;
            }
            // 行间距：行与行之间额外留出的垂直空白（行高本身不变，末行之后不留）。
            // 负值会让行互相压盖并破坏命中反算，直接忽略。
            if let Some(gap) = get_attr_float(component, "row-gap") {
                if gap > 0.0 {
                    list.row_gap = gap;
                }
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                tracing::debug!("List background_color set to: {:?}", bg_color);
                list.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                list.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                list.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                list.border_radius = border_radius;
            }

            // 外框总开关 + `border: 1px solid #x` 简写（与 Tree/Table 同一解析）：
            // `border: false` 只关掉四周一圈（行分隔线不受影响）；简写仅在未显式写
            // border-width / border-color 时填充，二者共存时以显式单值为准。
            match component.attributes.get("border") {
                Some(AttrValue::Bool(b)) => list.show_border = Some(*b),
                Some(AttrValue::String(s)) => {
                    let v = s.trim().to_ascii_lowercase();
                    list.show_border = match v.as_str() {
                        "false" | "0" | "off" | "none" => Some(false),
                        "true" | "1" | "on" => Some(true),
                        _ => None,
                    };
                }
                Some(AttrValue::Border(w, _style, color)) => {
                    if list.border_width.is_none() {
                        if let AttrValue::Number(n, _) = **w {
                            list.border_width = Some(n);
                        }
                    }
                    if list.border_color.is_none() {
                        match &**color {
                            AttrValue::Color(s) | AttrValue::String(s) => list.border_color = Some(s.clone()),
                            _ => {}
                        }
                    }
                    list.show_border = Some(true);
                }
                _ => {}
            }

            // 行分隔线：List 旧行为没有行线，故未写任何一项时保持不画（零回归）；
            // `row-line: true` 开启，只配 `row-line-color` / `row-line-width` 亦视为开启意图。
            match component.attributes.get("row-line") {
                Some(AttrValue::Bool(b)) => list.show_row_line = Some(*b),
                Some(AttrValue::String(s)) => list.show_row_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => list.show_row_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "row-line-color") {
                list.row_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "row-line-width") {
                if w > 0.0 {
                    list.row_line_width = Some(w);
                }
            }

            // 空态（M53·H13，advice §19）：
            // - `empty-text: "暂无数据"` 让空数据有一行居中提示，业务不必再灌一行假数据；
            // - 旧的「无数据 + 有行模板 ⇒ 兜底画 5 行模板字面量」改为显式 `demo-when-empty: true`。
            //   那 5 行不做字段插值（`resolve_template` 在 data 为空时整段跳过），等于把 `$info`
            //   这类模板源码画给用户，故只作为文档预览开关保留，默认关。
            if let Some(v) = get_attr_string(component, "empty-text") {
                list.empty_text = v;
            }
            match component.attributes.get("demo-when-empty") {
                Some(AttrValue::Bool(b)) => list.demo_when_empty = *b,
                Some(AttrValue::String(s)) => {
                    list.demo_when_empty =
                        !matches!(s.trim().to_ascii_lowercase().as_str(), "" | "0" | "false" | "off" | "no" | "none")
                }
                Some(AttrValue::Number(n, _)) => list.demo_when_empty = *n != 0.0,
                _ => {}
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView 同一套语义，默认开）：
            // `scroll-easing="off"` 关闭补间追及，`scroll-inertia="off"` 关闭松手滑行；
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                list.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                list.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            // M35·P2：行标签省略号/最大行数（交 List::render_label_at 的 elide_row_text 消费）。
            if let Some(v) = get_attr_string(component, "elide") {
                list.elide = v;
            }
            if let Some(n) = get_attr_float(component, "max-lines") {
                list.max_lines = n.max(0.0) as usize;
            }

            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    list.hover_bg_color = Some(color.clone());
                }
            }

            if !component.clicked_attributes.is_empty() {
                if let Some(color) = pseudo_color(&component.clicked_attributes, "background-color") {
                    list.clicked_bg_color = Some(color);
                }
            }

            for child in &component.children {
                tracing::debug!("List child tag: {}", child.tag);
                if child.tag == "ListItemLayout" {
                    tracing::debug!("Found ListItemLayout with {} children", child.children.len());
                    if let Some(inner) = child.children.first() {
                        tracing::debug!("Setting inner template: {}", inner.tag);
                        list.set_item_layout_template(inner.clone());
                    } else {
                        list.set_item_layout_template(child.clone());
                    }
                    break;
                }
            }

            tracing::debug!("Created List at ({}, {}) size ({}, {}) with {} items, item_height={}",
                layout.x, layout.y, layout.width, layout.height, list.item_count, list.item_height);
            Some(Arc::new(Mutex::new(Box::new(list) as Box<dyn Widget>)))
        }
        "Tree" => {
            let mut tree = crate::component::widget::tree::Tree::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 字符串 id：供 WidgetFactory::with_tree_by_id 命令式定位（初始化展开/勾选等）
            if let Some(id) = get_attr_string(component, "id") {
                tree.id = id;
            }

            if let Some(row_height) = get_attr_float(component, "row-height") {
                tree.row_height = row_height;
            }
            if let Some(indent) = get_attr_float(component, "indent-width") {
                tree.indent_width = indent;
            }

            // 断言类开关属性：`checkable: true`、`checkable: "false"`、`checkable: 0` 三种写法都认
            let flag = |name: &str| -> Option<bool> {
                match component.attributes.get(name) {
                    Some(AttrValue::Bool(b)) => Some(*b),
                    Some(AttrValue::String(s)) => Some(!matches!(
                        s.trim().to_ascii_lowercase().as_str(),
                        "0" | "false" | "off" | "no" | "none"
                    )),
                    Some(AttrValue::Number(n, _)) => Some(*n != 0.0),
                    _ => None,
                }
            };
            // 取值类属性折文本：`default-selected: 3` 这种裸数字写法也要能按 key 命中
            let text = |name: &str| -> Option<String> {
                match component.attributes.get(name) {
                    Some(AttrValue::String(s)) | Some(AttrValue::Color(s)) => Some(s.clone()),
                    Some(AttrValue::Number(n, _)) => Some(format!("{}", n)),
                    Some(AttrValue::Bool(b)) => Some(b.to_string()),
                    _ => None,
                }
            };

            // 复选框显隐：`checkable`（历史名）与 `show-checkbox`（Element Plus 口径）等价
            if let Some(v) = flag("checkable").or_else(|| flag("show-checkbox")) {
                tree.checkable = v;
            }

            // M15·B2 增强：`drop-into: true` 让根层源也可放入节点内部（改父子）；
            // 不写即保持旧的「根层只做同级换序 + 回写绑定模型」手感。
            if let Some(v) = flag("drop-into") {
                tree.drop_into = v;
            }

            // 初始展开/选中/勾选（数据首次到达时应用一次，见 Tree::apply_defaults）
            if let Some(v) = flag("default-expand-all") {
                tree.default_expand_all = v;
            }
            if let Some(level) = get_attr_float(component, "default-expand-level") {
                tree.default_expand_level = level.max(0.0) as usize;
            }
            if let Some(spec) = text("default-expanded") {
                tree.default_expanded_paths = crate::component::widget::tree::Tree::parse_path_list(&spec);
            }
            if let Some(v) = text("default-selected") {
                let v = v.trim();
                tree.default_selected = if v.is_empty() { None } else { Some(v.to_string()) };
            }
            if let Some(v) = text("default-checked") {
                tree.default_checked_keys = crate::component::widget::tree::Tree::parse_key_list(&v);
            }

            // searchable: 是否可搜索过滤（实际关键词经 set_search_keyword 命令式接入）
            if let Some(AttrValue::Bool(v)) = component.attributes.get("searchable") {
                tree.searchable = *v;
            } else if let Some(AttrValue::String(v)) = component.attributes.get("searchable") {
                tree.searchable = v == "true" || v == "1";
            } else if let Some(AttrValue::Number(v, _)) = component.attributes.get("searchable") {
                tree.searchable = *v != 0.0;
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                tree.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                tree.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                tree.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                tree.border_radius = border_radius;
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开）：
            // `scroll-easing="off"` 关闭补间追及，`scroll-inertia="off"` 关闭松手滑行；
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                tree.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                tree.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            // 支持 `border: 1px solid #x` 简写：与 Layout 一致解析，避免简写在 Tree 上被忽略。
            // 仅当未显式写 border-width/border-color 时才用简写填充，二者共存时以显式单值为准。
            if tree.border_width.is_none() && tree.border_color.is_none() {
                if let Some(AttrValue::Border(w, _style, color)) = component.attributes.get("border") {
                    if let AttrValue::Number(n, _) = **w {
                        tree.border_width = Some(n);
                    }
                    match &**color {
                        AttrValue::Color(s) | AttrValue::String(s) => tree.border_color = Some(s.clone()),
                        _ => {}
                    }
                }
            }

            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    tree.hover_bg_color = Some(color.clone());
                }
            }

            if !component.clicked_attributes.is_empty() {
                if let Some(color) = pseudo_color(&component.clicked_attributes, "background-color") {
                    tree.clicked_bg_color = Some(color);
                }
            }

            // 从 TreeItemLayout 子节点提取模板
            for child in &component.children {
                if child.tag == "TreeItemLayout" {
                    if let Some(inner) = child.children.first() {
                        tree.set_item_layout_template(inner.clone());
                    } else {
                        tree.set_item_layout_template(child.clone());
                    }
                    break;
                }
            }

            tracing::debug!("Created Tree at ({}, {}) size ({}, {}), row_height={}, indent={}",
                layout.x, layout.y, layout.width, layout.height, tree.row_height, tree.indent_width);
            Some(Arc::new(Mutex::new(Box::new(tree) as Box<dyn Widget>)))
        }
        "Table" => {
            let mut table = crate::component::widget::table::Table::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 设置行高
            if let Some(row_height) = get_attr_float(component, "row-height") {
                table.row_height = row_height;
            }
            // 行间距：行与行之间额外留出的垂直空白（行高本身不变，末行之后不留）。
            // 负值会让行互相压盖并破坏命中反算，直接忽略。
            if let Some(gap) = get_attr_float(component, "row-gap") {
                if gap > 0.0 {
                    table.row_gap = gap;
                }
            }
            if let Some(header_height) = get_attr_float(component, "header-height") {
                table.header_height = header_height;
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开，双轴共用）：
            // `scroll-easing="off"` 关闭补间追及，`scroll-inertia="off"` 关闭松手滑行；
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                table.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                table.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            // 单元格合并：`span-method: "注册名"`，名字对应 register_table_span_method 登记的纯函数
            if let Some(name) = get_attr_string(component, "span-method") {
                table.span_method = Some(name);
            }

            // 首列复选框选择列：`selectable: true` 启用行勾选 + 表头全选；`checkbox-width` 自定义选择列宽。
            // 必须在 balance_column_widths 之前设置，列宽自适应才能扣除 gutter。
            match component.attributes.get("selectable") {
                Some(AttrValue::Bool(b)) => table.selectable = *b,
                Some(AttrValue::String(s)) => table.selectable = s != "false" && s != "0",
                _ => {}
            }
            if let Some(cw) = get_attr_float(component, "checkbox-width") {
                if cw > 0.0 {
                    table.checkbox_width = cw;
                }
            }

            // 设置样式属性（与 Tree 一致的模式）
            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                table.background_color = Some(bg_color);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                table.border_color = Some(border_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                table.border_width = Some(border_width);
            }
            if let Some(hover_bg) = get_attr_string(component, "hover-bg-color") {
                table.hover_bg_color = Some(hover_bg);
            }

            // 行分隔线：未写时默认开启。`row-line: false` 关闭；`row-line-color` / `row-line-width` 自定义样式。
            // 显式写过本开关即视为「要画这族线」，不再强制要求同时配 `border-color`。
            match component.attributes.get("row-line") {
                Some(AttrValue::Bool(b)) => table.show_row_line = Some(*b),
                Some(AttrValue::String(s)) => table.show_row_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => table.show_row_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "row-line-color") {
                table.row_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "row-line-width") {
                if w > 0.0 {
                    table.row_line_width = Some(w);
                }
            }

            // 列分隔线：未写时默认关闭。`column-line: true` 开启；`column-line-color` / `column-line-width` 自定义样式。
            match component.attributes.get("column-line") {
                Some(AttrValue::Bool(b)) => table.show_column_line = Some(*b),
                Some(AttrValue::String(s)) => table.show_column_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => table.show_column_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "column-line-color") {
                table.column_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "column-line-width") {
                if w > 0.0 {
                    table.column_line_width = Some(w);
                }
            }

            // 表头行线 / 列线：与表体同名的两族各自独立，不写则继承表体同族开关与样式。
            // 典型用法：表头要网格、表体只要横线 → `column-line: false` + `header-column-line: true`；
            // 只要内线不要外框 → `border: false` + `column-line-color: #e4e7ed`。
            match component.attributes.get("header-row-line") {
                Some(AttrValue::Bool(b)) => table.header_row_line = Some(*b),
                Some(AttrValue::String(s)) => table.header_row_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => table.header_row_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "header-row-line-color") {
                table.header_row_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "header-row-line-width") {
                if w > 0.0 {
                    table.header_row_line_width = Some(w);
                }
            }
            match component.attributes.get("header-column-line") {
                Some(AttrValue::Bool(b)) => table.header_column_line = Some(*b),
                Some(AttrValue::String(s)) => table.header_column_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => table.header_column_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "header-column-line-color") {
                table.header_column_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "header-column-line-width") {
                if w > 0.0 {
                    table.header_column_line_width = Some(w);
                }
            }

            // 外框开关：`border: false` 只关掉四周一圈（内线仍按各自配置画），
            // `border: true` 即便没写 `border-color`/`border-width` 也按主题色画一圈；
            // `border: 1px solid #ccc` 简写同 Tree：仅在未显式写单值时填充。
            match component.attributes.get("border") {
                Some(AttrValue::Bool(b)) => table.show_border = Some(*b),
                Some(AttrValue::String(s)) => {
                    let v = s.trim().to_ascii_lowercase();
                    table.show_border = match v.as_str() {
                        "false" | "0" | "off" | "none" => Some(false),
                        "true" | "1" | "on" => Some(true),
                        _ => None,
                    };
                }
                Some(AttrValue::Border(w, _style, color)) => {
                    if table.border_width.is_none() {
                        if let AttrValue::Number(n, _) = **w {
                            table.border_width = Some(n);
                        }
                    }
                    if table.border_color.is_none() {
                        match &**color {
                            AttrValue::Color(s) | AttrValue::String(s) => table.border_color = Some(s.clone()),
                            _ => {}
                        }
                    }
                    table.show_border = Some(true);
                }
                _ => {}
            }

            // 单行颜色直写（免注册回调）：`row-bg-color: "2=#FFF7E6, u1004=#F0F9EB"`，
            // 选择子可为可见行下标或行 `key()`；与 `row-style` 回调并存（回调字段优先，缺的由此补齐）。
            if let Some(spec) = get_attr_string(component, "row-bg-color") {
                for (sel, color) in crate::component::widget::table::Table::parse_row_color_spec(&spec) {
                    table.set_row_bg_color(&sel, Some(&color));
                }
            }
            if let Some(spec) = get_attr_string(component, "row-text-color") {
                for (sel, color) in crate::component::widget::table::Table::parse_row_color_spec(&spec) {
                    table.set_row_text_color(&sel, Some(&color));
                }
            }

            // Table 的选中（锁定）行背景：来自 `:clicked { background-color }` 伪类。
            if !component.clicked_attributes.is_empty() {
                if let Some(color) = pseudo_color(&component.clicked_attributes, "background-color") {
                    table.clicked_bg_color = Some(color);
                }
            }

            // 表级 editable：为 true 时，让所有列都变为可编辑（与列级 editable 取或）
            let table_editable = match component.attributes.get("editable") {
                Some(AttrValue::Bool(b)) => *b,
                Some(AttrValue::String(s)) => s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => *n != 0.0,
                _ => false,
            };

            // 表头配色：可选，未指定时渲染回退主题色（与本次改动前行为一致）
            if let Some(AttrValue::String(s)) = component.attributes.get("header-bg-color") {
                table.header_bg_color = Some(s.clone());
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("header-text-color") {
                table.header_text_color = Some(s.clone());
            }

            // 斑马纹（隔行底纹）：`stripe: true` 开启；`stripe-bg-color` 自定义条纹色（缺省按主题自动取档）。
            match component.attributes.get("stripe") {
                Some(AttrValue::Bool(b)) => table.stripe = *b,
                Some(AttrValue::String(s)) => table.stripe = s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => table.stripe = *n != 0.0,
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "stripe-bg-color") {
                table.stripe_bg_color = Some(c);
            }

            // 单行自定义样式：`row-style: "注册名"` 对应 register_table_row_style 登记的回调
            if let Some(name) = get_attr_string(component, "row-style") {
                table.set_row_style(Some(name));
            }

            // M35·P2：单元格省略号/最大行数（交 Table::fit_text 消费）。
            if let Some(v) = get_attr_string(component, "elide") {
                table.elide = v;
            }
            if let Some(n) = get_attr_float(component, "max-lines") {
                table.max_lines = n.max(0.0) as usize;
            }

            // 列宽拖拽开关：`column-resizable: false` 关闭（默认开启）
            let table_resizable = match component.attributes.get("column-resizable") {
                Some(AttrValue::Bool(b)) => *b,
                Some(AttrValue::String(s)) => s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => *n != 0.0,
                _ => true,
            };
            table.columns_resizable = table_resizable;

            // 树形表格：`tree: true` 开启；`expand-all: true` 默认展开全部节点
            match component.attributes.get("tree") {
                Some(AttrValue::Bool(b)) => table.tree_enabled = *b,
                Some(AttrValue::String(s)) => table.tree_enabled = s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => table.tree_enabled = *n != 0.0,
                _ => {}
            }
            match component.attributes.get("expand-all") {
                Some(AttrValue::Bool(b)) => table.tree_default_expand_all = *b,
                Some(AttrValue::String(s)) => table.tree_default_expand_all = s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => table.tree_default_expand_all = *n != 0.0,
                _ => {}
            }

            // 解析列定义和行模板
            //
            // 多级表头：`Column` 内再嵌 `Column`/`TableColumnLayout` 时，外层只贡献表头
            // 分组标题（写入叶子的 header_chain），不产出列；不含列子节点的 `Column`
            // 才是叶子列，其子节点（Label/Button/Image 等）作为该列的单元格模板。

            // 逐层解析列（递归展开嵌套表头分组，按声明顺序产出叶子列）。
            fn parse_table_columns(
                nodes: &[Component],
                prefix: &[String],
                table_editable: bool,
                table_resizable: bool,
                out: &mut Vec<crate::component::widget::table::TableColumn>,
            ) {
                use crate::component::widget::table::{FixedColumn, TableColumn};
                for child in nodes {
                    if child.tag != "TableColumnLayout" && child.tag != "Column" {
                        continue;
                    }
                    let field = child.attributes.get("field")
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    let title = child.attributes.get("title")
                        .or(child.attributes.get("header"))
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();

                    // 含列子节点 → 表头分组：压入标题链后递归，不产出列。
                    if child.children.iter().any(|c| c.tag == "Column" || c.tag == "TableColumnLayout") {
                        let mut next = prefix.to_vec();
                        if !title.is_empty() {
                            next.push(title.clone());
                        }
                        parse_table_columns(&child.children, &next, table_editable, table_resizable, out);
                        continue;
                    }

                    let width = child.attributes.get("width")
                        .and_then(|v| match v {
                            AttrValue::String(s) => s.parse::<f32>().ok(),
                            AttrValue::Number(n, _) => Some(*n),
                            _ => None,
                        })
                        .unwrap_or(100.0);
                    let editable = child.attributes.get("editable")
                        .and_then(|v| match v {
                            AttrValue::String(s) => s.parse::<bool>().ok(),
                            AttrValue::Number(n, _) => Some(*n != 0.0),
                            AttrValue::Bool(b) => Some(*b),
                            _ => None,
                        })
                        .unwrap_or(false) || table_editable;
                    // 锁定列：`fixed: "left" | "right"`，`fixed: true` 等同 left（对齐 Element UI）
                    let fixed = match child.attributes.get("fixed") {
                        Some(AttrValue::String(s)) => match s.as_str() {
                            "right" => FixedColumn::Right,
                            "left" | "true" | "1" => FixedColumn::Left,
                            _ => FixedColumn::None,
                        },
                        Some(AttrValue::Bool(b)) => if *b { FixedColumn::Left } else { FixedColumn::None },
                        Some(AttrValue::Number(n, _)) => if *n != 0.0 { FixedColumn::Left } else { FixedColumn::None },
                        _ => FixedColumn::None,
                    };
                    // 列宽约束：`min-width` 拖拽下限（默认 40），`max-width` 拖拽上限（缺省不限）
                    let min_width = child.attributes.get("min-width")
                        .and_then(|v| match v {
                            AttrValue::String(s) => s.parse::<f32>().ok(),
                            AttrValue::Number(n, _) => Some(*n),
                            _ => None,
                        })
                        .unwrap_or(40.0);
                    let max_width = child.attributes.get("max-width")
                        .and_then(|v| match v {
                            AttrValue::String(s) => s.parse::<f32>().ok(),
                            AttrValue::Number(n, _) => Some(*n),
                            _ => None,
                        });
                    // `resizable: false` 禁止拖拽本列宽度（缺省跟随表级 column-resizable）
                    let resizable = match child.attributes.get("resizable") {
                        Some(AttrValue::Bool(b)) => *b,
                        Some(AttrValue::String(s)) => s != "false" && s != "0",
                        Some(AttrValue::Number(n, _)) => *n != 0.0,
                        _ => table_resizable,
                    };

                    // 表头标题链：祖先分组标题 + 本列标题
                    let mut chain = prefix.to_vec();
                    chain.push(title.clone());

                    out.push(
                        TableColumn::new(&field, &title, width)
                            .with_editable(editable)
                            .with_template(child.children.clone())
                            .with_fixed(fixed)
                            .with_header_chain(chain)
                            .with_width_range(min_width, max_width)
                            .with_resizable(resizable),
                    );
                }
            }

            let base_header_h = table.header_height;
            let mut parsed_columns: Vec<crate::component::widget::table::TableColumn> = Vec::new();
            parse_table_columns(
                &component.children,
                &[],
                table_editable,
                table_resizable,
                &mut parsed_columns,
            );
            for col in parsed_columns {
                table.push_column(col);
            }
            // 多级表头：`header-height` 视作**单层**高度，按层数放大为表头总高。
            let col_depth = table.header_depth();
            if col_depth > 1 {
                table.header_height = base_header_h * col_depth as f32;
            }

            // 行模板（类似 TreeItemLayout）
            for child in &component.children {
                if child.tag == "TableRowLayout" {
                    if let Some(first_child) = child.children.first() {
                        table.set_row_layout_template(first_child.clone());
                    }
                }
            }

            // 列宽自适应填充：若各列固定宽度之和小于表格实际宽度，按比例铺满容器，避免右侧空白。
            table.balance_column_widths(layout.width);

            tracing::debug!("Created Table at ({}, {}) size ({}, {}), row_height={}, header_height={}",
                layout.x, layout.y, layout.width, layout.height, table.row_height, table.header_height);
            Some(Arc::new(Mutex::new(Box::new(table) as Box<dyn Widget>)))
        }
        "Dialog" => {
            let mut dialog = crate::component::widget::dialog::Dialog::new(
                layout.x, layout.y, layout.width, layout.height, ""
            );

            // 解析属性
            // 组件名（供 find_dialog_id_by_name 按名显隐）
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                dialog.name = s.clone();
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("title") {
                dialog.title = s.clone();
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("content") {
                dialog.content = s.clone();
            }
            // 布尔属性兼容两种写法：`modal: true`（Bool token）与 `modal: "true"`（字符串）
            match component.attributes.get("modal") {
                Some(AttrValue::Bool(b)) => dialog.is_modal = *b,
                Some(AttrValue::String(s)) => dialog.is_modal = s != "false" && s != "0",
                _ => {}
            }
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => dialog.is_visible = *b,
                Some(AttrValue::String(s)) => dialog.is_visible = s == "true" || s == "1",
                _ => {}
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                dialog.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                dialog.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                dialog.border_width = Some(bw);
            }
            // 是否显示内置确定/取消按钮（`show-buttons: false` 隐藏，内容区铺满做成全自定义）
            match component.attributes.get("show-buttons") {
                Some(AttrValue::Bool(b)) => dialog.show_buttons = *b,
                Some(AttrValue::String(s)) => dialog.show_buttons = s != "false" && s != "0",
                _ => {}
            }
            // 右上角 × 开关（`closable: false` 隐藏并禁用；遮罩/内置按钮关闭不受影响）
            match component.attributes.get("closable") {
                Some(AttrValue::Bool(b)) => dialog.closable = *b,
                Some(AttrValue::String(s)) => dialog.closable = s != "false" && s != "0",
                _ => {}
            }
            // 点遮罩（对话框外部）是否关闭（模态/非模态统一管；`mask-closable: false` 时只能走 × / 内置按钮）
            match component.attributes.get("mask-closable") {
                Some(AttrValue::Bool(b)) => dialog.mask_closable = *b,
                Some(AttrValue::String(s)) => dialog.mask_closable = s != "false" && s != "0",
                _ => {}
            }
            // 记录 Overlay 源 id（事件打标签用），= Dialog 的 component.id
            dialog.dialog_id = component.id;
            // 构建自定义内容子组件：内容区绝对矩形 = 标题栏之下、内置按钮（若有）之上，
            // 左右各留 PAD。子件由 Dialog 内部手动布局、持有并在 Overlay 内渲染（不进主注册表）。
            {
                const PAD: f32 = 20.0;
                let cx = layout.x + PAD;
                let cy = layout.y + dialog.title_bar_height;
                let cw = (layout.width - 2.0 * PAD).max(0.0);
                let reserved_bottom = if dialog.show_buttons { dialog.button_area_height } else { PAD };
                let ch = (layout.height - dialog.title_bar_height - reserved_bottom).max(0.0);
                if !component.children.is_empty() {
                    dialog.build_content_children(component, cx, cy, cw, ch);
                }
            }

            tracing::debug!("Created Dialog at ({}, {}) size ({}, {}), title='{}', modal={}, visible={}, show_buttons={}, content_children={}",
                layout.x, layout.y, layout.width, layout.height, dialog.title, dialog.is_modal, dialog.is_visible, dialog.show_buttons, dialog.content_children.len());
            Some(Arc::new(Mutex::new(Box::new(dialog) as Box<dyn Widget>)))
        }
        "FloatLayout" => {
            let mut fl = crate::component::widget::float_layout::FloatLayout::new(
                layout.x, layout.y, layout.width, layout.height
            );
            // 组件名（供 find_float_layout_by_name 按名显隐）/ 字符串 id
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                fl.name = s.clone();
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("id") {
                fl.id = s.clone();
            }
            // 布尔属性兼容两种写法：`visible: true`（Bool token）与 `visible: "true"`（字符串）
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => fl.is_visible = *b,
                Some(AttrValue::String(s)) => fl.is_visible = s == "true" || s == "1",
                _ => {}
            }
            if let Some(v) = get_attr_float(component, "min-width") { fl.min_width = v; }
            if let Some(v) = get_attr_float(component, "min-height") { fl.min_height = v; }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                fl.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                fl.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                fl.border_width = Some(bw);
            }
            if let Some(r) = get_attr_float(component, "border-radius") {
                fl.border_radius = r;
            }
            // 右上角「收起」球开关（`collapsible: false` 隐藏并禁用；已收起态点球复展不受限）
            match component.attributes.get("collapsible") {
                Some(AttrValue::Bool(b)) => fl.collapsible = *b,
                Some(AttrValue::String(s)) => fl.collapsible = s != "false" && s != "0",
                _ => {}
            }
            // 记录 Overlay 源 id（事件打标签用），= FloatLayout 的 component.id
            fl.float_id = component.id;
            // 构建自定义内容子组件：内容区绝对矩形 = 面板整块四边各留 PAD。
            // 子件由 FloatLayout 内部手动布局、持有并在 Overlay 内渲染（不进主注册表）。
            {
                const PAD: f32 = 16.0;
                let cx = layout.x + PAD;
                let cy = layout.y + PAD;
                let cw = (layout.width - 2.0 * PAD).max(0.0);
                let ch = (layout.height - 2.0 * PAD).max(0.0);
                if !component.children.is_empty() {
                    fl.build_content_children(component, cx, cy, cw, ch);
                }
            }

            tracing::debug!("Created FloatLayout at ({}, {}) size ({}, {}), name='{}', visible={}, children={}",
                layout.x, layout.y, layout.width, layout.height, fl.name, fl.is_visible, fl.children.len());
            Some(Arc::new(Mutex::new(Box::new(fl) as Box<dyn Widget>)))
        }
        "Drawer" => {
            let mut drawer = crate::component::widget::drawer::Drawer::new(
                layout.x, layout.y, layout.width, layout.height, ""
            );

            // 解析属性
            if let Some(AttrValue::String(s)) = component.attributes.get("title") {
                drawer.title = s.clone();
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("content") {
                drawer.content = s.clone();
            }
            // 滑出方向：left / right / top / bottom（缺省 right）；坐标与贴边尺寸已由 locate 按 placement 算好
            if let Some(AttrValue::String(s)) = component.attributes.get("placement") {
                use crate::component::widget::drawer::DrawerPlacement;
                drawer.placement = match s.to_lowercase().replace('_', "-").as_str() {
                    "left" => DrawerPlacement::Left,
                    "top" => DrawerPlacement::Top,
                    "bottom" => DrawerPlacement::Bottom,
                    _ => DrawerPlacement::Right,
                };
            }
            // 布尔属性兼容两种写法：`visible: true`（Bool token）与 `visible: "true"`（字符串）
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => drawer.is_visible = *b,
                Some(AttrValue::String(s)) => drawer.is_visible = s == "true" || s == "1",
                _ => {}
            }
            match component.attributes.get("close-on-click-modal") {
                Some(AttrValue::Bool(b)) => drawer.close_on_click_modal = *b,
                Some(AttrValue::String(s)) => drawer.close_on_click_modal = s != "false" && s != "0",
                _ => {}
            }
            // 右上角 ✕ 开关（`closable: false` 隐藏并禁用；遮罩关闭由 close-on-click-modal 独立管）
            match component.attributes.get("closable") {
                Some(AttrValue::Bool(b)) => drawer.closable = *b,
                Some(AttrValue::String(s)) => drawer.closable = s != "false" && s != "0",
                _ => {}
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                drawer.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                drawer.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                drawer.border_width = Some(bw);
            }
            // 记录 Overlay 源 id（事件打标签用），= Drawer 的 component.id
            drawer.drawer_id = component.id;
            // 构建自定义内容子组件：内容区绝对矩形 = 标题栏之下、面板底边之上，
            // 左右各留 PAD。子件由 Drawer 内部手动布局、持有并在 Overlay 内渲染（不进主注册表）。
            {
                const PAD: f32 = 20.0;
                let cx = layout.x + PAD;
                let cy = layout.y + drawer.title_bar_height;
                let cw = (layout.width - 2.0 * PAD).max(0.0);
                let ch = (layout.height - drawer.title_bar_height - PAD).max(0.0);
                if !component.children.is_empty() {
                    drawer.build_content_children(component, cx, cy, cw, ch);
                }
            }

            tracing::debug!("Created Drawer at ({}, {}) size ({}, {}), title='{}', visible={}, content_children={}",
                layout.x, layout.y, layout.width, layout.height, drawer.title, drawer.is_visible, drawer.content_children.len());
            Some(Arc::new(Mutex::new(Box::new(drawer) as Box<dyn Widget>)))
        }
        "Popup" => {
            let mut popup = crate::component::widget::popup::Popup::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 解析属性
            if let Some(AttrValue::String(s)) = component.attributes.get("content") {
                popup.content = s.clone();
            }
            // 布尔属性兼容 Bool token 与字符串两种写法
            match component.attributes.get("close-on-click-outside") {
                Some(AttrValue::Bool(b)) => popup.close_on_click_outside = *b,
                Some(AttrValue::String(s)) => popup.close_on_click_outside = s != "false" && s != "0",
                _ => {}
            }
            match component.attributes.get("shadow") {
                Some(AttrValue::Bool(b)) => popup.show_shadow = *b,
                Some(AttrValue::String(s)) => popup.show_shadow = s != "false" && s != "0",
                _ => {}
            }
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => popup.is_visible = *b,
                Some(AttrValue::String(s)) => popup.is_visible = s == "true" || s == "1",
                _ => {}
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("padding") {
                if let Ok(p) = s.parse::<f32>() {
                    popup.padding = p;
                }
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                popup.name = s.clone();
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                popup.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                popup.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                popup.border_width = Some(bw);
            }

            tracing::debug!("Created Popup at ({}, {}) size ({}, {}), content='{}', close_on_click_outside={}, shadow={}, visible={}, padding={}",
                layout.x, layout.y, layout.width, layout.height, popup.content, popup.close_on_click_outside, popup.show_shadow, popup.is_visible, popup.padding);
            Some(Arc::new(Mutex::new(Box::new(popup) as Box<dyn Widget>)))
        }
        "ContextMenu" => {
            let mut menu = crate::component::widget::context_menu::ContextMenu::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                menu.name = s.clone();
            }
            match component.attributes.get("close-on-click-outside") {
                Some(AttrValue::Bool(b)) => menu.close_on_click_outside = *b,
                Some(AttrValue::String(s)) => menu.close_on_click_outside = s != "false" && s != "0",
                _ => {}
            }
            // 菜单项：子节点 ContextMenuItem { label/text: "..." }（亦兼容 MenuItem 别名）；
            // 分割线：子节点 ContextMenuSeparator { }（或 MenuItem { type: "separator" }），占一行且不可点击；
            // 级联子菜单：项内再嵌套 ContextMenuItem 子节点，悬停父项时在其右侧展开子面板（可任意深度）；
            // 富样式：icon / shortcut(accelerator/key) / enabled|disabled / color / background-color(bg) /
            //         font-size / font-family / font-weight(bold) 均可逐项覆盖。
            fn build_context_menu_items(children: &[Component]) -> Vec<crate::component::widget::context_menu::ContextMenuItem> {
                use crate::component::widget::context_menu::ContextMenuItem;
                fn attr_bool(ch: &Component, key: &str) -> Option<bool> {
                    match ch.attributes.get(key) {
                        Some(AttrValue::Bool(b)) => Some(*b),
                        Some(AttrValue::String(s)) => Some(!(s == "false" || s == "0")),
                        _ => None,
                    }
                }
                let mut out = Vec::new();
                for ch in children {
                    let tag = ch.tag.to_lowercase();
                    if tag == "contextmenuseparator" || tag == "menu-separator" || tag == "menuseparator" {
                        out.push(ContextMenuItem::separator());
                    } else if tag == "contextmenuitem" || tag == "menu-item" || tag == "menuitem" {
                        let is_sep = get_attr_string(ch, "type")
                            .map(|t| t.trim().eq_ignore_ascii_case("separator"))
                            .unwrap_or(false);
                        if is_sep {
                            out.push(ContextMenuItem::separator());
                            continue;
                        }
                        let label = get_attr_string(ch, "label").or_else(|| get_attr_string(ch, "text"));
                        let kids = build_context_menu_items(&ch.children);
                        match label {
                            Some(l) if !l.is_empty() => {
                                let mut node = if kids.is_empty() {
                                    ContextMenuItem::leaf(l)
                                } else {
                                    ContextMenuItem::branch(l, kids)
                                };
                                if let Some(ic) = get_attr_string(ch, "icon") {
                                    node.icon = Some(ic);
                                }
                                if let Some(sc) = get_attr_string(ch, "shortcut")
                                    .or_else(|| get_attr_string(ch, "accelerator"))
                                    .or_else(|| get_attr_string(ch, "key"))
                                {
                                    node.shortcut = Some(sc);
                                }
                                node.enabled = match attr_bool(ch, "enabled") {
                                    Some(v) => v,
                                    None => !attr_bool(ch, "disabled").unwrap_or(false),
                                };
                                if let Some(c) = get_attr_color(ch, "color") {
                                    node.color = Some(c);
                                }
                                if let Some(c) = get_attr_color_style(ch, "background-color").or_else(|| get_attr_color_style(ch, "bg")) {
                                    node.background_color = Some(c);
                                }
                                if let Some(s) = get_attr_float(ch, "font-size") {
                                    node.font_size = Some(s);
                                }
                                if let Some(f) = get_attr_string(ch, "font-family") {
                                    node.font_family = Some(f);
                                }
                                if let Some(w) = get_attr_string(ch, "font-weight") {
                                    node.bold = w.eq_ignore_ascii_case("bold") || w == "true" || w == "700";
                                }
                                if attr_bool(ch, "bold").unwrap_or(false) {
                                    node.bold = true;
                                }
                                out.push(node);
                            }
                            _ => {
                                if !kids.is_empty() {
                                    out.extend(kids);
                                }
                            }
                        }
                    }
                }
                out
            }
            menu.items = build_context_menu_items(&component.children);

            tracing::debug!("Created ContextMenu name='{}' at ({}, {}) size ({}, {}) with {} root items",
                menu.name, layout.x, layout.y, layout.width, layout.height, menu.items.len());
            Some(Arc::new(Mutex::new(Box::new(menu) as Box<dyn Widget>)))
        }
        "Radio" | "RadioGroup" => {
            let mut radio = crate::component::widget::radio::RadioGroup::new(
                layout.x, layout.y, layout.width, layout.height
            );
            
            let mut options: Vec<crate::component::widget::select::SelectOption> = Vec::new();
            for child in &component.children {
                let tag_lower = child.tag.to_lowercase();
                if tag_lower == "option" || tag_lower == "radio" {
                    let label = get_attr_string(child, "label")
                        .or_else(|| get_attr_string(child, "text"))
                        .or_else(|| get_attr_string(child, "value"))
                        .unwrap_or_default();
                    let value = get_attr_string(child, "value")
                        .or_else(|| get_attr_string(child, "key"))
                        .unwrap_or_else(|| label.clone());
                    
                    if !label.is_empty() {
                        options.push(crate::component::widget::select::SelectOption::new(&label, &value));
                        tracing::debug!("Added radio option: label={}, value={}", label, value);
                    }
                }
            }
            radio.set_options(options);

            if let Some(font_size) = get_attr_float(component, "font-size") {
                radio.font_size = font_size;
            }
            if let Some(direction) = get_attr_string(component, "direction") {
                radio.direction = match direction.to_lowercase().as_str() {
                    "vertical" | "v" => crate::component::widget::radio::RadioDirection::Vertical,
                    _ => crate::component::widget::radio::RadioDirection::Horizontal,
                };
            }
            if let Some(item_height) = get_attr_float(component, "item-height") {
                radio.item_height = item_height;
            }
            if let Some(radio_size) = get_attr_float(component, "radio-size") {
                radio.radio_size = radio_size;
            }
            if let Some(spacing) = get_attr_float(component, "spacing") {
                radio.spacing = spacing;
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                radio.border_color = Some(border_color);
            }

            tracing::debug!("Created RadioGroup at ({}, {}) size ({}, {}) with {} options", 
                layout.x, layout.y, layout.width, layout.height, radio.options.len());
            Some(Arc::new(Mutex::new(Box::new(radio) as Box<dyn Widget>)))
        }
        "Tab" | "TabControl" => {
            let mut tab = crate::component::widget::tab::TabControl::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(tab_height) = get_attr_float(component, "tab-height") {
                tab.tab_height = tab_height;
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                tab.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                tab.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                tab.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                tab.border_radius = border_radius;
            }
            if let Some(closable) = get_attr_bool(component, "closable") {
                tab.closable = closable;
            }
            if let Some(addable) = get_attr_bool(component, "addable") {
                tab.addable = addable;
            }
            // 锁定切换（switchable="false"）：点击主栏/副栏页签均不切换，程序化 select_page 仍可用
            if let Some(sw) = get_attr_bool(component, "switchable") {
                tab.switchable = sw;
            }
            // 溢出滚动两端箭头图标（横向=左/右、竖向=上/下）：可经属性配置，缺省纯文字 "<"/">"
            if let Some(g) = get_attr_string(component, "scroll-arrow-prev")
                .or_else(|| get_attr_string(component, "scroll-arrow-left")) {
                tab.scroll_arrow_prev = g;
            }
            if let Some(g) = get_attr_string(component, "scroll-arrow-next")
                .or_else(|| get_attr_string(component, "scroll-arrow-right")) {
                tab.scroll_arrow_next = g;
            }
            if let Some(style) = get_attr_string(component, "tab-style") {
                tab.tab_style = match style.as_str() {
                    "line" | "underline" => crate::component::widget::tab::TabStyle::Line,
                    _ => crate::component::widget::tab::TabStyle::Card,
                };
            }
            // T2/T3：标签栏摆放方位（top/bottom/left/right，缺省 top）
            if let Some(pos) = get_attr_string(component, "tab-position") {
                tab.tab_position = match pos.as_str() {
                    "bottom" => crate::component::widget::tab::TabPosition::Bottom,
                    "left" => crate::component::widget::tab::TabPosition::Left,
                    "right" => crate::component::widget::tab::TabPosition::Right,
                    _ => crate::component::widget::tab::TabPosition::Top,
                };
            }
            // 字符串 id：供 WidgetFactory::with_tab_by_id 命令式按 id 定位（如运行时切换 tab_position）
            if let Some(id) = get_attr_string(component, "id") {
                tab.id = id;
            }
            // 从子节点解析标签页（T4：命名内容模板池 + type 键 + first-child 包裹修复）
            let mut item_tpl: Option<huiyu_gui_ui::tree::tokenizer::Component> = None;
            // 把一段子节点集合折算为内容模板：单→直接取，多→包裹进 VLayout（修复仅首子被采用），空→自身
            let wrap_content = |c: &huiyu_gui_ui::tree::tokenizer::Component| -> huiyu_gui_ui::tree::tokenizer::Component {
                use huiyu_gui_ui::tree::tokenizer::Component as Cmp;
                match c.children.len() {
                    0 => c.clone(),
                    1 => c.children.first().unwrap().clone(),
                    _ => {
                        let mut v = Cmp::new("VLayout".to_string());
                        v.children = c.children.clone();
                        v
                    }
                }
            };
            for child in &component.children {
                match child.tag.as_str() {
                    // T1：标签项自定义模板（一段嵌入 DSL），整条标签栏共用；非标签页，采集后于循环后应用以折算各页宽度
                    "TabItemLayout" | "TabLabelTemplate" => {
                        item_tpl = Some(child.clone());
                    }
                    // T4：命名内容模板入池（键=name/type/key），供 TabPage 以 type 引用、或 data 动态页实例化
                    "TabTemplate" | "PageTemplate" | "TabContentTemplate" => {
                        let name = get_attr_string(child, "name")
                            .or_else(|| get_attr_string(child, "type"))
                            .or_else(|| get_attr_string(child, "key"))
                            .unwrap_or_default();
                        if !name.is_empty() {
                            let content = wrap_content(child);
                            tab.register_template(&name, content);
                        }
                    }
                    "TabPage" | "TabItem" => {
                        let title = get_attr_string(child, "title")
                            .or_else(|| get_attr_string(child, "text"))
                            .or_else(|| get_attr_string(child, "label"))
                            .unwrap_or_default();
                        if title.is_empty() {
                            continue;
                        }
                        // 页签禁用（disabled="true"）：灰显不可点，其余页正常切换
                        let page_disabled = get_attr_bool(child, "disabled").unwrap_or(false);
                        let page_idx = if child.children.is_empty() {
                            // 无内联内容：带 type 键则引用命名模板（内容构建/渲染时惰性解析），否则空页仅标题
                            match get_attr_string(child, "type")
                                .or_else(|| get_attr_string(child, "template"))
                                .or_else(|| get_attr_string(child, "key"))
                            {
                                Some(k) => tab.add_page_with_type(&title, &k),
                                None => tab.add_page(&title),
                            }
                        } else {
                            // 有内联内容：单子直接取，多子包裹进 VLayout（first-child 包裹修复）
                            let content = wrap_content(child);
                            tab.add_page_with_template(&title, content)
                        };
                        if page_disabled {
                            tab.set_page_disabled(page_idx, true);
                        }
                    }
                    _ => {}
                }
            }

            // T1：应用标签项模板（此时所有页已加入，据模板重算各页宽度）
            if let Some(t) = item_tpl {
                tab.set_item_template(t);
            }

            tracing::debug!("Created TabControl at ({}, {}) size ({}, {}) with {} pages",
                layout.x, layout.y, layout.width, layout.height, tab.get_page_count());
            Some(Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)))
        }
        "ScrollView" => {
            use huiyu_gui_ui::tree::tokenizer::Component as Cmp;
            let mut scroll = crate::component::widget::scrollview::ScrollView::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                scroll.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                scroll.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                scroll.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                scroll.border_radius = border_radius;
            }
            // 滚轮滚动速度倍率（默认 1.0）：乘到本容器及其内部 List/Tree/Table/TextArea 的滚轮增量上。
            if let Some(speed) = get_attr_float(component, "scroll-speed") {
                scroll.scroll_speed = speed.max(0.0);
            }
            // 渐进曲线（默认开）：滚轮逐格补间 + 轨道点击/程序化跳转 ease-out。`scroll-easing="off"` 关闭。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                scroll.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            // 惯性(momentum)（默认开）：连续滚轮/触屏拖动后按末速度指数衰减滑行。`scroll-inertia="off"` 关闭。
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                scroll.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            // 网格底纹（设计器画布类区域）：`grid-size: 24px` 声明间距（<=0 不画），`grid-color` 声明点色。
            // 只能由容器自绘——本容器底色不透明，外部叠放的画布永远被它盖住。
            if let Some(step) = get_attr_float(component, "grid-size") {
                scroll.grid_size = step;
            }
            if let Some(gc) = get_attr_color_style(component, "grid-color") {
                scroll.grid_color = Some(gc);
            }

            // 存储内容模板：将直接子节点包装成 VLayout（space 属性用于垂直间距），
            // 复用 ScrollView 内部的 VLayout 布局机制进行垂直堆叠
            if !component.children.is_empty() {
                let space = get_attr_float(component, "space").unwrap_or(0.0);
                let mut vlayout = Cmp::new("VLayout".to_string());
                vlayout.children = component.children.clone();
                if space > 0.0 {
                    vlayout.attributes.insert("space".to_string(), AttrValue::Number(space, None));
                }
                scroll.set_content_template(Some(vlayout));
            }

            tracing::debug!("Created ScrollView at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(scroll) as Box<dyn Widget>)))
        }
        "Canvas" => {
            let mut canvas = crate::component::widget::canvas::Canvas::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 传递 UI 声明的 id 名，供多画布场景按 id 分发各自的绘制逻辑
            if let Some(id) = get_attr_string(component, "id") {
                canvas.id = id;
            }
            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                canvas.background_color = Some(bg_color);
            }
            if let Some(border_color) = get_attr_color_style(component, "border-color") {
                canvas.border_color = Some(border_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                canvas.border_width = Some(border_width);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                canvas.border_radius = border_radius;
            }

            tracing::debug!("Created Canvas at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(canvas) as Box<dyn Widget>)))
        }
        "Html" => {
            let mut html = crate::component::widget::html::Html::new(
                layout.x, layout.y, layout.width, layout.height
            );
            // handle（webview 句柄）：优先 .ui 声明的 id；缺省以组件数字 id 兜底，保证全局唯一。
            if let Some(id) = get_attr_string(component, "id") {
                html.handle = id;
            } else {
                html.handle = format!("html_{}", component.id);
            }
            // url/src 同义：均为「外链 URL 或本地 html 文件路径」，落地到同一字段（HtmlContent::Url）。
            // src 贴合 <iframe src>/Video 命名习惯；二者皆给时以 url 为准（url 支持 {{}} 绑定，src 为静态路径）。
            if let Some(u) = get_attr_url(component, "url") {
                html.url = u;
            } else if let Some(s) = get_attr_url(component, "src") {
                html.url = s;
            }
            if let Some(h) = get_attr_string(component, "html") {
                html.html = h;
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                html.background_color = bg;
            }
            if let Some(v) = get_attr_bool(component, "visible") {
                html.visible = v;
            }
            // new-window：target=_blank/window.open 处置策略（same|deny），缺省 same。
            if let Some(nw) = get_attr_string(component, "new-window") {
                html.new_window = nw;
            }
            // hosts：逗号分隔导航白名单（空=不限）。
            if let Some(hs) = get_attr_string(component, "hosts") {
                html.hosts = hs;
            }
            tracing::debug!("Created Html handle={} at ({}, {}) size ({}, {})",
                html.handle, layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(html) as Box<dyn Widget>)))
        }
        "MouseArea" => {
            let mut area = crate::component::widget::mouse_area::MouseArea::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(id) = get_attr_string(component, "id") {
                area.id = id;
            }
            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                area.background_color = Some(bg_color);
            }
            if let Some(border_color) = get_attr_color_style(component, "border-color") {
                area.border_color = Some(border_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                area.border_width = Some(border_width);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                area.border_radius = border_radius;
            }
            if let Some(enabled) = get_attr_bool(component, "enabled") {
                area.enabled = enabled;
            }
            if let Some(hover) = get_attr_bool(component, "hover-enabled") {
                area.hover_enabled = hover;
            }
            if let Some(btns) = get_attr_string(component, "accepted-buttons") {
                area.accepted_buttons = btns;
            }
            if let Some(throttle) = get_attr_float(component, "event-throttle") {
                area.event_throttle_ms = throttle.max(0.0) as u64;
            }
            tracing::debug!("Created MouseArea at ({}, {}) size ({}, {}), enabled={}, hover={}",
                layout.x, layout.y, layout.width, layout.height, area.enabled, area.hover_enabled);
            Some(Arc::new(Mutex::new(Box::new(area) as Box<dyn Widget>)))
        }
        "Surface" => {
            let mut surface = crate::component::widget::surface::Surface::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 传递 UI 声明的 id 名，供多曲面场景按 id 分发各自的绘制逻辑
            if let Some(id) = get_attr_string(component, "id") {
                surface.id = id;
            }
            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                surface.background_color = Some(bg_color);
            }
            if let Some(border_color) = get_attr_color_style(component, "border-color") {
                surface.border_color = Some(border_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                surface.border_width = Some(border_width);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                surface.border_radius = border_radius;
            }
            if let Some(on_top) = get_attr_bool(component, "z-order-on-top") {
                surface.z_order_on_top = on_top;
            }

            tracing::debug!("Created Surface at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(surface) as Box<dyn Widget>)))
        }
        "Mask" => {
            use crate::component::widget::mask::{Mask, MaskCutout};
            let mut mask = Mask::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(id) = get_attr_string(component, "id") {
                mask.id = id;
            }
            if let Some(c) = get_attr_color(component, "color").or_else(|| get_attr_color(component, "background-color")) {
                mask.color = c;
            }
            if let Some(r) = get_attr_float(component, "radius") {
                mask.radius = r;
            }
            if let Some(cc) = get_attr_bool(component, "close-on-click") {
                mask.close_on_click = cc;
            }
            if let Some(v) = get_attr_bool(component, "visible") {
                mask.visible = v;
            }
            // 可选镂空区（聚光灯）：子节点 MaskCutout 的 x/y 为相对遮罩左上角偏移
            for child in &component.children {
                if child.tag == "MaskCutout" {
                    let cx = get_attr_float(child, "x").unwrap_or(0.0);
                    let cy = get_attr_float(child, "y").unwrap_or(0.0);
                    let cw = get_attr_float(child, "width").unwrap_or(0.0);
                    let ch = get_attr_float(child, "height").unwrap_or(0.0);
                    let mut cutout = MaskCutout::new(cx, cy, cw, ch);
                    if let Some(r) = get_attr_float(child, "radius") { cutout.radius = r; }
                    if let Some(bc) = get_attr_color_style(child, "border-color") { cutout.border_color = Some(bc); }
                    if let Some(bw) = get_attr_float(child, "border-width") { cutout.border_width = bw; }
                    mask.cutout = Some(cutout);
                }
            }

            tracing::debug!("Created Mask at ({}, {}) size ({}, {}), cutout={}, close_on_click={}",
                layout.x, layout.y, layout.width, layout.height, mask.cutout.is_some(), mask.close_on_click);
            Some(Arc::new(Mutex::new(Box::new(mask) as Box<dyn Widget>)))
        }
        "Badge" => {
            let mut badge = crate::component::widget::badge::Badge::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(value) = get_attr_string(component, "value") {
                badge.value = value;
            }
            if let Some(max) = get_attr_float(component, "max") {
                badge.max = Some(max as i64);
            }
            if let Some(is_dot) = get_attr_bool(component, "is-dot") {
                badge.is_dot = is_dot;
            }
            if let Some(hidden) = get_attr_bool(component, "hidden") {
                badge.hidden = hidden;
            }
            if let Some(badge_type) = get_attr_string(component, "type") {
                badge.badge_type = badge_type;
            }
            if let Some(show_zero) = get_attr_bool(component, "show-zero") {
                badge.show_zero = show_zero;
            }
            if let Some(color) = get_attr_color(component, "color") {
                badge.color = Some(color);
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                badge.font_size = font_size;
            }
            // 自定义展示内容：前后缀文本、定位角、偏移、文字色、描边
            if let Some(prefix) = get_attr_string(component, "prefix") {
                badge.prefix = prefix;
            }
            if let Some(suffix) = get_attr_string(component, "suffix") {
                badge.suffix = suffix;
            }
            if let Some(corner) = get_attr_string(component, "corner") {
                badge.corner = corner;
            }
            if let Some(ox) = get_attr_float(component, "offset-x") {
                badge.offset_x = ox;
            }
            if let Some(oy) = get_attr_float(component, "offset-y") {
                badge.offset_y = oy;
            }
            if let Some(tc) = get_attr_color(component, "text-color") {
                badge.text_color = Some(tc);
            }
            if let Some(bc) = get_attr_color(component, "border-color") {
                badge.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                badge.border_width = bw;
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                badge.background_color = Some(bg);
            }

            // 子组件由 Badge 内部创建并渲染（不进入 WidgetRegistry），
            // 保证"先画内容、后画徽标标记"的 z-order；子树整体递归收集
            let mut children = Vec::new();
            for (child_component, child_layout) in component.children.iter().zip(layout.children.iter()) {
                collect_badge_children(child_component, child_layout, dpi, &mut children);
            }
            badge.set_children(children);

            tracing::debug!("Created Badge at ({}, {}) size ({}, {}), value={:?}, is_dot={}, children={}",
                layout.x, layout.y, layout.width, layout.height, badge.value, badge.is_dot,
                badge.content_count());
            Some(Arc::new(Mutex::new(Box::new(badge) as Box<dyn Widget>)))
        }
        "Chart" => {
            use crate::component::widget::chart::{Chart, ChartType, ValuePosition, split_list, split_numbers, split_points, split_matrix};
            let mut chart = Chart::new(layout.x, layout.y, layout.width, layout.height);

            if let Some(t) = get_attr_string(component, "type") {
                chart.chart_type = ChartType::from_str(&t);
            }
            if let Some(title) = get_attr_string(component, "title") {
                chart.title = Some(title);
            }
            if let Some(cats) = get_attr_string(component, "categories") {
                chart.categories = split_list(&cats);
            }
            if let Some(vals) = get_attr_string(component, "values") {
                chart.values = split_numbers(&vals);
            }
            if let Some(vals) = get_attr_string(component, "values2") {
                chart.values2 = split_numbers(&vals);
            }
            if let Some(vals) = get_attr_string(component, "values3") {
                chart.values3 = split_numbers(&vals);
            }
            if let Some(pts) = get_attr_string(component, "points") {
                chart.points = split_points(&pts);
            }
            if let Some(colors) = get_attr_string(component, "colors") {
                chart.colors = split_list(&colors).iter().filter_map(|s| parse_color(s)).collect();
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                chart.background_color = bg;
            }
            if let Some(m) = get_attr_float(component, "max-value") {
                chart.max_value = Some(m);
            }
            if let Some(name) = get_attr_string(component, "series-name") {
                chart.series_name = Some(name);
            }
            if let Some(name) = get_attr_string(component, "series-name2") {
                chart.series_name2 = Some(name);
            }
            if let Some(name) = get_attr_string(component, "series-name3") {
                chart.series_name3 = Some(name);
            }
            if let Some(sv) = get_attr_bool(component, "show-value") {
                chart.show_value = sv;
            }
            if let Some(vp) = get_attr_string(component, "value-position") {
                chart.value_position = ValuePosition::from_str(&vp);
            }
            if let Some(m) = get_attr_string(component, "matrix") {
                chart.matrix = split_matrix(&m);
            }
            if let Some(cy) = get_attr_string(component, "categories-y") {
                chart.categories_y = split_list(&cy);
            }
            if let Some(bs) = get_attr_string(component, "bubble-size") {
                chart.sizes = split_numbers(&bs);
            }

            tracing::debug!("Created Chart type={:?} at ({}, {}) size ({}, {}), values={:?}, categories={:?}",
                chart.chart_type, layout.x, layout.y, layout.width, layout.height, chart.values, chart.categories);
            Some(Arc::new(Mutex::new(Box::new(chart) as Box<dyn Widget>)))
        }
        "Breadcrumb" => {
            use crate::component::widget::breadcrumb::Breadcrumb;
            let mut bc = Breadcrumb::new(layout.x, layout.y);
            bc.widget_width = layout.width.max(200.0);
            bc.widget_height = if layout.height > 1.0 { layout.height } else { 30.0 };
            if let Some(sep) = get_attr_string(component, "separator") {
                bc.set_separator(&sep);
            }
            for child in &component.children {
                if child.tag == "BreadcrumbItem" {
                    let label = get_attr_string(child, "label").unwrap_or_default();
                    let href = get_attr_string(child, "href");
                    if !label.is_empty() {
                        bc.add_item(&label, href.as_deref());
                    }
                }
            }
            tracing::debug!("Created Breadcrumb with {} items", bc.get_item_count());
            Some(Arc::new(Mutex::new(Box::new(bc) as Box<dyn Widget>)))
        }
        "Steps" => {
            use crate::component::widget::steps::Steps;
            let mut steps = Steps::new(layout.x, layout.y, layout.width.max(200.0), if layout.height > 1.0 { layout.height } else { 80.0 });
            for child in &component.children {
                if child.tag == "Step" {
                    let label = get_attr_string(child, "label").unwrap_or_default();
                    if !label.is_empty() {
                        steps.add_step(&label);
                    }
                }
            }
            if let Some(cur) = get_attr_float(component, "current") {
                steps.go_to_step(cur as usize);
            }
            Some(Arc::new(Mutex::new(Box::new(steps) as Box<dyn Widget>)))
        }
        "Pagination" => {
            use crate::component::widget::pagination::Pagination;
            let mut pg = Pagination::new(layout.x, layout.y, layout.width.max(200.0), if layout.height > 1.0 { layout.height } else { 36.0 });
            // 数字/布尔/字符串属性统一转为文本走 set_attr（与运行时数据绑定同一解析入口）
            let attr_text = |v: &AttrValue| -> Option<String> {
                match v {
                    AttrValue::Number(n, _) => Some(format!("{}", *n as i64)),
                    AttrValue::Bool(b) => Some(if *b { "true".to_string() } else { "false".to_string() }),
                    AttrValue::String(s) | AttrValue::Color(s) => Some(s.clone()),
                    _ => None,
                }
            };
            for key in ["total", "page-size", "current", "pager-count", "page-size-options",
                "show-total", "show-first", "show-last", "show-prev", "show-next",
                "show-jumper", "show-size-changer", "size-mode"] {
                if let Some(v) = component.attributes.get(key).and_then(attr_text) {
                    pg.set_attr(key, &v);
                }
            }
            tracing::debug!("Created Pagination total={} page_size={} current={}", pg.total, pg.page_size, pg.current);
            Some(Arc::new(Mutex::new(Box::new(pg) as Box<dyn Widget>)))
        }
        "MenuBar" => {
            use crate::component::widget::menu_bar::{MenuBar, MenuItem};
            // 尊重显式宽度（如头部账号菜单芯片）；未给宽度（wrap_content→0）时回退 200
            let mut mb = MenuBar::new(layout.x, layout.y, if layout.width > 1.0 { layout.width } else { 200.0 });
            mb.height = if layout.height > 1.0 { layout.height } else { 30.0 };
            // 字符串 id：供 WidgetFactory::with_menu_bar_by_id 命令式定位（on_create/回调动 态编辑菜单）
            if let Some(id) = get_attr_string(component, "id") {
                mb.id = id;
            }
            // theme: light → 融入浅底（白色头部）；默认深色保持历史外观
            if let Some(t) = get_attr_string(component, "theme") {
                mb.light = t.trim().eq_ignore_ascii_case("light");
            }
            // 顶级菜单文字字号（默认 14）与项左右内边距（默认 20，越大项间距越宽松）
            if let Some(fs) = get_attr_float(component, "font-size") {
                mb.font_size = fs;
            }
            if let Some(ip) = get_attr_float(component, "item-padding") {
                mb.item_padding = ip;
            }
            // 下拉子项解析：MenuItem { label shortcut enabled checked @click } 为普通项；
            // 级联分支：Menu { label ... }（与顶级 Menu 同标签，嵌在 Menu 内任意深度）→ 悬停展开子面板；
            // 分割线：子节点 MenuSeparator{} 或 MenuItem { type: "separator" }（与 ContextMenu 写法一致）。
            fn parse_menu_bar_items(children: &[Component]) -> Vec<MenuItem> {
                let mut out: Vec<MenuItem> = Vec::new();
                for sub in children {
                    let tagl = sub.tag.to_lowercase();
                    if tagl == "menuseparator" || tagl == "menu-separator" || tagl == "contextmenuseparator" {
                        out.push(MenuItem::set_separator());
                        continue;
                    }
                    if tagl == "menu" {
                        // 级联分支项：自身无 @click 时仅展开子面板；子项递归解析（可任意深度）
                        let sl = get_attr_string(sub, "label")
                            .or_else(|| get_attr_string(sub, "text"))
                            .unwrap_or_default();
                        let mut bitem = MenuItem::new(&sl);
                        if let Some(sc) = get_attr_string(sub, "shortcut") {
                            bitem = bitem.with_shortcut(&sc);
                        }
                        if let Some(h) = get_attr_string(sub, "@click") {
                            bitem = bitem.with_click_handler(&h);
                        }
                        let kids = parse_menu_bar_items(&sub.children);
                        if !kids.is_empty() {
                            bitem = bitem.with_submenu(kids);
                        }
                        out.push(bitem);
                        continue;
                    }
                    if tagl == "menuitem" || tagl == "menu-item" {
                        if get_attr_string(sub, "type")
                            .map(|t| t.trim().eq_ignore_ascii_case("separator"))
                            .unwrap_or(false)
                        {
                            out.push(MenuItem::set_separator());
                            continue;
                        }
                        let sl = get_attr_string(sub, "label")
                            .or_else(|| get_attr_string(sub, "text"))
                            .unwrap_or_default();
                        let mut sitem = MenuItem::new(&sl);
                        if let Some(sc) = get_attr_string(sub, "shortcut") {
                            sitem = sitem.with_shortcut(&sc);
                        }
                        if let Some(h) = get_attr_string(sub, "@click") {
                            sitem = sitem.with_click_handler(&h);
                        }
                        // enabled 默认 true；显式 enabled:false 或 disabled:true 时置灰
                        let enabled = match sub.attributes.get("enabled") {
                            Some(AttrValue::Bool(b)) => *b,
                            Some(AttrValue::String(s)) => !(s == "false" || s == "0"),
                            _ => true,
                        };
                        let disabled = match sub.attributes.get("disabled") {
                            Some(AttrValue::Bool(b)) => *b,
                            Some(AttrValue::String(s)) => s != "false" && s != "0",
                            _ => false,
                        };
                        sitem = sitem.with_enabled(enabled && !disabled);
                        // checked: true → 项前绘 ✓（原型勾选项：显示侧边栏 / 问题 / 编译输出 / 符号查找）
                        let checked = match sub.attributes.get("checked") {
                            Some(AttrValue::Bool(b)) => *b,
                            Some(AttrValue::String(s)) => s == "true" || s == "1",
                            _ => false,
                        };
                        sitem.checked = checked;
                        out.push(sitem);
                    }
                }
                out
            }
            for child in &component.children {
                if child.tag == "Menu" {
                    let label = get_attr_string(child, "label").unwrap_or_default();
                    let mut item = MenuItem::new(&label);
                    if let Some(sc) = get_attr_string(child, "shortcut") {
                        item = item.with_shortcut(&sc);
                    }
                    let submenu = parse_menu_bar_items(&child.children);
                    if !submenu.is_empty() {
                        item = item.with_submenu(submenu);
                    }
                    mb.add_menu(item);
                }
            }
            Some(Arc::new(Mutex::new(Box::new(mb) as Box<dyn Widget>)))
        }
        "SpeedDial" => {
            use crate::component::widget::speed_dial::{
                SpeedDial, SpeedDialArrangement, SpeedDialDirection, SpeedDialItem, SpeedDialItemShape,
            };
            // 触发钮默认圆形 56x56；显式给定宽高时尊重之
            let w = if layout.width > 1.0 { layout.width } else { 56.0 };
            let mut sd = SpeedDial::new(layout.x, layout.y, w);
            sd.height = if layout.height > 1.0 { layout.height } else { w };
            if let Some(id) = get_attr_string(component, "id") {
                sd.id = id;
            }
            // 名称标识（供 find_speed_dial_by_name 按名显隐）
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                sd.name = s.clone();
            }
            // 可见性（浮层常驻 Overlay 注册开关）：兼容 `visible: true`（Bool）与 `visible: "true"`（字符串），默认 false。
            // `visible: {{字段}}`（Interpolation）在本处落默认 false，真实显隐由绑定重放走
            // [`WidgetRegistry::set_widget_attr`] 的 SpeedDial 分支代发（在那里注册/注销 Overlay）。
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => sd.is_visible = *b,
                Some(AttrValue::String(s)) => sd.is_visible = s == "true" || s == "1",
                _ => {}
            }
            if let Some(icon) = get_attr_string(component, "icon") {
                sd.icon = icon;
            }
            if let Some(c) = get_attr_color(component, "background-color") {
                sd.bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "icon-color") {
                sd.icon_color = c;
            }
            if let Some(d) = get_attr_string(component, "direction") {
                sd.direction = match d.trim().to_lowercase().as_str() {
                    "down" => SpeedDialDirection::Down,
                    "left" => SpeedDialDirection::Left,
                    "right" => SpeedDialDirection::Right,
                    _ => SpeedDialDirection::Up,
                };
            }
            if let Some(a) = get_attr_string(component, "arrangement") {
                sd.arrangement = match a.trim().to_lowercase().as_str() {
                    "grid" => SpeedDialArrangement::Grid,
                    _ => SpeedDialArrangement::Linear,
                };
            }
            if let Some(s) = get_attr_string(component, "item-shape") {
                sd.item_shape = match s.trim().to_lowercase().as_str() {
                    "pill" => SpeedDialItemShape::Pill,
                    _ => SpeedDialItemShape::Circle,
                };
            }
            if let Some(v) = get_attr_float(component, "item-size") {
                sd.item_size = v;
            }
            if let Some(v) = get_attr_float(component, "item-width") {
                sd.item_width = v;
            }
            if let Some(v) = get_attr_float(component, "spacing") {
                sd.spacing = v;
            }
            if let Some(b) = get_attr_bool(component, "show-panel-bg") {
                sd.show_panel_bg = b;
            }
            if let Some(c) = get_attr_color(component, "panel-bg-color") {
                sd.panel_bg_color = c;
            }
            if let Some(r) = get_attr_float(component, "panel-radius") {
                sd.panel_radius = r;
            }
            // 子项解析：SpeedDialItem { label icon enabled background-color @click }
            for child in &component.children {
                let tagl = child.tag.to_lowercase();
                if tagl == "speeddialitem" || tagl == "speed-dial-item" {
                    let label = get_attr_string(child, "label")
                        .or_else(|| get_attr_string(child, "text"))
                        .unwrap_or_default();
                    let mut item = SpeedDialItem::new(&label);
                    if let Some(ic) = get_attr_string(child, "icon") {
                        item = item.with_icon(ic);
                    }
                    if let Some(h) = get_attr_string(child, "@click") {
                        item = item.with_click_handler(&h);
                    }
                    if let Some(c) = get_attr_color(child, "background-color") {
                        item = item.with_background_color(c);
                    }
                    let enabled = match child.attributes.get("enabled") {
                        Some(AttrValue::Bool(b)) => *b,
                        Some(AttrValue::String(s)) => !(s == "false" || s == "0"),
                        _ => true,
                    };
                    let disabled = match child.attributes.get("disabled") {
                        Some(AttrValue::Bool(b)) => *b,
                        Some(AttrValue::String(s)) => s != "false" && s != "0",
                        _ => false,
                    };
                    item = item.with_enabled(enabled && !disabled);
                    sd.add_item(item);
                }
            }
            Some(Arc::new(Mutex::new(Box::new(sd) as Box<dyn Widget>)))
        }
        "ToolBar" => {
            use crate::component::widget::tool_bar::{ToolBar, ToolBarButton};
            let mut tb = ToolBar::new(layout.x, layout.y, layout.width.max(200.0), if layout.height > 1.0 { layout.height } else { 40.0 });
            if let Some(bw) = get_attr_float(component, "button-width") {
                tb.button_width = bw;
            }
            let mut idx = 0usize;
            for child in &component.children {
                if child.tag == "ToolButton" {
                    let label = get_attr_string(child, "label").unwrap_or_default();
                    // icon 值单字符按字符图标渲染，多字符视为图片资源路径（构建期解码缓存）。
                    let btn = match get_attr_string(child, "icon") {
                        Some(s) if s.chars().count() == 1 => {
                            ToolBarButton::new(&label, idx).with_icon(s.chars().next().unwrap())
                        }
                        Some(s) => ToolBarButton::new(&label, idx).with_icon_src(&s),
                        None => ToolBarButton::new(&label, idx),
                    };
                    tb.buttons.push(btn);
                    if let Some(h) = get_attr_string(child, "@click") {
                        if let Some(btn) = tb.buttons.last_mut() {
                            btn.click_handler = Some(h);
                        }
                    }
                    idx += 1;
                }
            }
            Some(Arc::new(Mutex::new(Box::new(tb) as Box<dyn Widget>)))
        }
        "Upload" => {
            use crate::component::widget::upload::UploadComponent;
            let mut up = UploadComponent::new(
                layout.x, layout.y,
                layout.width.max(200.0),
                if layout.height > 1.0 { layout.height } else { 120.0 },
            );
            if let Some(mf) = get_attr_float(component, "max-files") {
                up.max_files = mf as usize;
            }
            if let Some(accept) = get_attr_string(component, "accept") {
                let exts: Vec<&str> = accept.split(',').map(|s| s.trim()).collect();
                up.set_allowed_extensions(exts);
            }
            Some(Arc::new(Mutex::new(Box::new(up) as Box<dyn Widget>)))
        }
        "FileDialog" => {
            use crate::component::widget::file_dialog::{FileDialog, FileDialogMode};
            let w = if layout.width > 1.0 { layout.width } else { 480.0 };
            let h = if layout.height > 1.0 { layout.height } else { 360.0 };
            let mut fd = FileDialog::new(layout.x, layout.y, w, h);
            if let Some(t) = get_attr_string(component, "title") {
                fd = fd.with_title(&t);
            }
            let mode = get_attr_string(component, "mode").unwrap_or_else(|| "open".to_string());
            fd.mode = match mode.as_str() {
                "save" => FileDialogMode::Save,
                "directory" => FileDialogMode::Directory,
                _ => FileDialogMode::Open,
            };
            if let Some(filters) = get_attr_string(component, "filters") {
                for f in filters.split(',') {
                    let f = f.trim();
                    if !f.is_empty() { fd.add_filter(f); }
                }
            }
            Some(Arc::new(Mutex::new(Box::new(fd) as Box<dyn Widget>)))
        }
        "MessageBox" => {
            use crate::component::widget::message_dialog::MessageBox;
            use crate::component::widget::common::MessageType;
            let w = if layout.width > 1.0 { layout.width } else { 400.0 };
            let h = if layout.height > 1.0 { layout.height } else { 200.0 };
            let mut mb = MessageBox::new(layout.x, layout.y, w, h);
            if let Some(t) = get_attr_string(component, "title") { mb = mb.with_title(&t); }
            if let Some(m) = get_attr_string(component, "message") { mb = mb.with_message(&m); }
            if let Some(mt) = get_attr_string(component, "type") {
                mb = mb.with_type(match mt.as_str() {
                    "warning" => MessageType::Warning,
                    "error" => MessageType::Error,
                    "success" => MessageType::Success,
                    _ => MessageType::Info,
                });
            }
            Some(Arc::new(Mutex::new(Box::new(mb) as Box<dyn Widget>)))
        }
        "ProgressDialog" => {
            use crate::component::widget::progress_dialog::ProgressDialog;
            let w = if layout.width > 1.0 { layout.width } else { 420.0 };
            let h = if layout.height > 1.0 { layout.height } else { 180.0 };
            let mut pd = ProgressDialog::new(layout.x, layout.y, w, h);
            if let Some(t) = get_attr_string(component, "title") { pd = pd.with_title(&t); }
            if let Some(m) = get_attr_string(component, "message") { pd = pd.with_message(&m); }
            let min = get_attr_float(component, "min").unwrap_or(0.0);
            let max = get_attr_float(component, "max").unwrap_or(100.0);
            pd.set_range(min, max);
            if let Some(p) = get_attr_float(component, "progress") { pd.set_progress(p); }
            Some(Arc::new(Mutex::new(Box::new(pd) as Box<dyn Widget>)))
        }
        "AnimalDialog" => {
            use crate::component::widget::animal_dialog::AnimalDialog;
            let w = if layout.width > 1.0 { layout.width } else { 420.0 };
            let h = if layout.height > 1.0 { layout.height } else { 360.0 };
            let mut ad = AnimalDialog::new(layout.x, layout.y, w, h);
            if let Some(t) = get_attr_string(component, "title") { ad = ad.with_title(&t); }
            for child in &component.children {
                if child.tag == "AnimalOption" {
                    let name = get_attr_string(child, "name").unwrap_or_default();
                    let icon = get_attr_string(child, "icon").and_then(|s| s.chars().next()).unwrap_or('?');
                    let desc = get_attr_string(child, "description").unwrap_or_default();
                    if !name.is_empty() {
                        ad.add_animal(&name, icon, &desc);
                    }
                }
            }
            Some(Arc::new(Mutex::new(Box::new(ad) as Box<dyn Widget>)))
        }
        // Scene3D 仅在 3d feature 下存在：非 3d 构建不识别该标签，落入下方
        // `_` 分支按未知控件跳过（不创建组件，页面上无 Scene3D）。
        #[cfg(feature = "3d")]
        "Scene3D" => {
            use crate::component::widget::scene3d::{EntityDesc, LightDesc, Scene3D};
            let mut s3d = Scene3D::new(layout.x, layout.y, layout.width.max(200.0), if layout.height > 1.0 { layout.height } else { 200.0 });
            // M8·F4：字符串 id 供 WidgetFactory::with_scene3d_by_id 命令式定位（参照 Tree）。
            if let Some(s3d_id) = get_attr_string(component, "id") {
                s3d.id = s3d_id;
            }
            // 子标签先解析：<Entity3D>/<Light> 存在时丢弃未被定制的隐式实体/默认光占位
            for child in &component.children {
                if child.tag == "Entity3D" {
                    let mut e = EntityDesc::default();
                    for key in ["name", "mesh", "model", "texture", "normal-texture", "mr-texture", "color", "metallic", "roughness",
                        "emissive", "unlit", "uv-tiling", "uv-offset", "position", "scale",
                        "rotation-offset", "auto-rotate"] {
                        if let Some(v) = attr_to_text(child.attributes.get(key)) {
                            e.set_attr(key, &v);
                        }
                    }
                    s3d.add_entity(e);
                } else if child.tag == "Light" {
                    let mut l = LightDesc::default();
                    for key in ["type", "direction", "position", "color", "intensity", "range"] {
                        if let Some(v) = attr_to_text(child.attributes.get(key)) {
                            l.set_attr(key, &v);
                        }
                    }
                    s3d.add_light(l);
                }
            }
            // 顶层属性（场景级 + 隐式实体级，与 set_attr 同一入口）
            let attr_keys = ["name", "mesh", "model", "texture", "normal-texture", "mr-texture", "color", "metallic", "roughness",
                "emissive", "unlit", "uv-tiling", "uv-offset",
                "camera-fov", "camera-distance", "camera-position", "camera-target",
                "camera-near", "camera-far",
                "auto-rotate", "rotation-speed", "rotation-axis",
                "orbit",
                "light-direction", "light-intensity", "ambient-intensity", "background",
                "env-top", "env-horizon", "env-ground", "env-intensity",
                "shadow", "msaa", "z-order"];
            for key in &attr_keys {
                if let Some(text) = attr_to_text(component.attributes.get(*key)) {
                    s3d.apply_attr(key, &text);
                }
            }
            tracing::debug!("Created Scene3D entities={} lights={} at ({},{}) size ({},{})",
                s3d.entities.len(), s3d.lights.len(), s3d.x, s3d.y, s3d.width, s3d.height);
            Some(Arc::new(Mutex::new(Box::new(s3d) as Box<dyn Widget>)))
        }
        _ => {
            // M22·B2：源码通道工厂表命中 → 实例化（与内置臂同一 WidgetPtr 形态）。
            // 外壳 create_widget 已统一收口 `hidden: true` 与 `set_dsl_id` 回填，
            // 自定义组件因此自动获得两者语义；trait upcasting 把 dyn CustomWidget 升为 dyn Widget。
            if let Some(factory) = crate::ui::custom_widget::lookup_custom_widget_factory(tag) {
                let created = factory(component, layout, dpi);
                if let Some(cw) = created {
                    let w: Box<dyn Widget> = cw;
                    return Some(Arc::new(Mutex::new(w)));
                }
                tracing::debug!("Custom widget '{}' factory declined to create, skipping", tag);
                return None;
            }
            // M22·A6：两通道均未命中（既非内置、也无模板/工厂）——首次告警、去重，
            // 让「写错组件名不再页面空白无处可查」。跳过 `Component`（嵌套定义已在 A1 提取处告警）。
            warn_unknown_tag_once(tag);
            tracing::debug!("Unknown widget type: {}, skipping", tag);
            None
        }
    }
}

/// 未注册自定义 tag 的去重告警表（同一 tag 只在首次出现时 `warn`，避免每帧/每重建刷屏）。
static UNKNOWN_TAGS_WARNED: once_cell::sync::Lazy<std::sync::RwLock<HashSet<String>>> =
    once_cell::sync::Lazy::new(|| std::sync::RwLock::new(HashSet::new()));

/// 若 `tag` 是首次遇到的未知标签则 `warn` 一次。`Component` 为 A1 保留字，跳过（避免重复告警）。
fn warn_unknown_tag_once(tag: &str) {
    if tag == "Component" {
        return;
    }
    let need_warn = {
        let mut set = UNKNOWN_TAGS_WARNED.write().unwrap();
        set.insert(tag.to_string())
    };
    if need_warn {
        tracing::warn!(
            "M22 A6: 未知组件标签 '{}'（既非内置、也无 DSL 模板/源码工厂注册），已跳过、不创建 widget。\n\
             若为拼写错误请核对组件名；若为 DSL 自定义组件，请确认已在同一 .ui 顶层用 `Component {{ name: \"{}\" }}` 定义；\
             若为源码自定义组件，请确认已调用 register_custom_widget(\"{}\", factory)。",
            tag, tag, tag
        );
    }
}

/// 递归收集 Badge 的子组件树（前序遍历），为每个子组件调用 create_widget
/// 并以 (component.id, WidgetPtr) 形式缓存——Badge 渲染时按序绘制、事件转发时按 id 派发
fn collect_badge_children(component: &Component, layout: &LayoutResult, dpi: f32, out: &mut Vec<(u64, WidgetPtr)>) {
    if let Some(widget) = create_widget(component, layout, dpi) {
        out.push((layout.id, widget));
    }
    for (child_component, child_layout) in component.children.iter().zip(layout.children.iter()) {
        collect_badge_children(child_component, child_layout, dpi, out);
    }
}

fn get_attr_string(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::String(s)) => Some(s.clone()),
        Some(AttrValue::Color(c)) => Some(c.clone()),
        Some(AttrValue::Url(u)) => Some(u.clone()),
        _ => None,
    }
}

/// 把任意 AttrValue 折成文本（供组件 set_attr/apply_attr 统一入口）。
#[cfg(feature = "3d")]
fn attr_to_text(v: Option<&AttrValue>) -> Option<String> {
    match v? {
        AttrValue::Number(n, _) => Some(format!("{}", n)),
        AttrValue::Bool(b) => Some(if *b { "true" } else { "false" }.to_string()),
        AttrValue::String(s) | AttrValue::Color(s) | AttrValue::Url(s) => Some(s.clone()),
        _ => None,
    }
}

fn get_attr_float(component: &Component, key: &str) -> Option<f32> {
    match component.attributes.get(key) {
        Some(AttrValue::Number(v, unit)) => {
            match unit {
                Some(u) if u == "hx" => Some(*v),
                Some(u) if u == "dp" => Some(*v * 96.0 / 160.0),
                Some(u) if u == "pt" => Some(*v * 96.0 / 72.0),
                Some(u) if u == "px" => Some(*v),
                _ => Some(*v),
            }
        }
        _ => None,
    }
}

fn get_attr_url(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::Url(u)) => Some(u.clone()),
        Some(AttrValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

fn get_attr_bool(component: &Component, key: &str) -> Option<bool> {
    match component.attributes.get(key) {
        Some(AttrValue::Bool(b)) => Some(*b),
        _ => None,
    }
}

fn get_attr_color(component: &Component, key: &str) -> Option<huiyu_gui_ui::style::color::Color> {
    
    
    match component.attributes.get(key) {
        Some(AttrValue::Color(c)) => parse_color(c),
        Some(AttrValue::String(s)) => parse_color(s.as_str()),
        _ => None,
    }
}

/// 获取组件属性的颜色样式（同时支持纯色与 `linear-gradient(...)` 渐变）。
/// 属性缺失或无法识别时返回 `None`，调用方自行选择主题兜底。
fn get_attr_color_style(component: &Component, key: &str) -> Option<huiyu_gui_ui::style::color_style::ColorStyle> {
    let raw: Option<&String> = match component.attributes.get(key) {
        Some(AttrValue::Color(c)) => Some(c),
        Some(AttrValue::String(s)) => Some(s),
        _ => None,
    };
    raw.and_then(|s| crate::ui::gradient_util::parse_color_style(s))
}

/// 解析单个组件节点的「可继承纯色底色」，用于构建期沿祖先链为无显式底色的 Label 播种继承源。
///
/// 返回值语义：
/// - `background-color` 为（半）透明以外的纯色 → `Some(Explicit(c))`，可作为子树的继承底色；
/// - `background-color` 完全透明（alpha=0）→ `None`：视为透明容器，子组件继续向上穿透继承；
/// - 带图片/渐变背景（`background: url(...)` 或 `background-image`）→ `Some(ThemeSurface)`：
///   中断祖先链并退化为主题 surface 兜底，避免把祖父纯色铺在图片之上（也不劣于旧「白框」语义）；
/// - 无任何背景属性 → `None`：透明容器，子组件穿透继承父链底色。
pub(crate) fn node_solid_bg(component: &Component) -> Option<crate::component::widget::label::BgSource> {
    use crate::component::widget::label::BgSource;
    // 渐变背景视为「非纯色」：中断祖先链并退化为主题 surface 兜底——渐变端点需按图形
    // 包围盒计算，不能把祖父纯色铺在渐变之下，也不把渐变透传给子件继承。
    let bg_raw: Option<&String> = match component.attributes.get("background-color") {
        Some(AttrValue::Color(c)) => Some(c),
        Some(AttrValue::String(s)) => Some(s),
        _ => None,
    };
    if let Some(s) = bg_raw {
        if crate::ui::gradient_util::is_gradient_str(s) {
            return Some(BgSource::ThemeSurface);
        }
    }
    if let Some(c) = get_attr_color(component, "background-color") {
        if c.alpha == 0 {
            return None;
        }
        return Some(BgSource::Explicit(c));
    }
    let has_image_bg = matches!(component.attributes.get("background"), Some(AttrValue::Url(_)))
        || component.attributes.contains_key("background-image");
    if has_image_bg {
        return Some(BgSource::ThemeSurface);
    }
    None
}

/// 构建期沿祖先链计算每个组件的「继承底色来源」，产出 `component.id → BgSource` 映射。
///
/// 语义：`out[c.id] = c 的祖先（不含 c 自身）解析出的有效纯色`，供 Label 在 render 时
/// 无显式 background-color 时以此铺底。自身纯色会打断父链（自身即子树的祖先色）；
/// `Window` 无自身底色时以 `ThemeBackground` 兜底播种，使整页 Label 跟随主题背景色。
/// 纯计算，一次 O(n) 遍历组件树，不改动任何组件，也不依赖运行时父子指针。
pub(crate) fn compute_inherited_bg_map(
    components: &[Component],
    parent_ctx: Option<crate::component::widget::label::BgSource>,
    out: &mut HashMap<u64, crate::component::widget::label::BgSource>,
) {
    use crate::component::widget::label::BgSource;
    for c in components {
        // 本节点从祖先继承到的底色（Label 自身消费此值，与自身 background-color 无关）
        if let Some(bgs) = parent_ctx {
            out.insert(c.id, bgs);
        }
        // 自身纯色优先于继承（打断父链）；Window 无底色时以主题背景兜底播种
        let own = node_solid_bg(c).or(if c.tag == "Window" { Some(BgSource::ThemeBackground) } else { None });
        let child_ctx = own.or(parent_ctx);
        compute_inherited_bg_map(&c.children, child_ctx, out);
    }
}

/// 把继承底色注入刚创建的 Label/Text 控件：仅当该控件无显式 background-color 时生效。
/// 非 Label/Text、或该 id 无继承来源、或已有显式底色时均为无操作。
/// 供各构建路径在 `create_widget` 返回后统一调用，避免为 `create_widget` 增加父上下文参数
/// 而波及全部 40+ 组件的调用点。
///
/// 特例 `CheckBox`：它同样只画小方框与文字、不自铺整块背景，而增量重绘不替控件清底，
/// 故需要同一份继承底色来"同色擦除"上一帧字形（否则勾选/取消勾选后文字逐帧叠印变粗）。
///
/// 特例 `Button`（M48·H8，advice §12）：它总是画一块自身矩形填充，但状态底色可以解析成
/// 「不画」（`background-color: transparent`，或 `:active {}` 空块被工厂缺省注入 `transparent`），
/// 于是增量帧里上一帧的选中底色擦不掉，表现为「两个标签同时高亮」。同样注入本份继承底色，
/// 由 `Button::render` 仅在「本帧不画任何底色」时用它铺底（全量帧下该处本就是祖先色，逐像素不变）。
///
/// 特例 `Badge`：其内容子件（Label）由工厂内部创建、不进 registry，主树注入够不到，
/// 故这里下转 Badge 并把 `bg_map` 转交 [`Badge::inject_inherited_bg`]，沿完整祖先链为其子 Label 播种继承色。
pub(crate) fn apply_inherited_bg(
    widget: &WidgetPtr,
    component: &Component,
    bg_map: &HashMap<u64, crate::component::widget::label::BgSource>,
) {
    if component.tag == "Badge" {
        if let Ok(mut w) = widget.lock() {
            if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                badge.inject_inherited_bg(bg_map);
            }
        }
        return;
    }
    if component.tag == "CheckBox" {
        if let Some(&bgs) = bg_map.get(&component.id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                    checkbox.set_inherited_bg(Some(bgs));
                }
            }
        }
        return;
    }
    if component.tag == "Button" {
        if let Some(&bgs) = bg_map.get(&component.id) {
            if let Ok(mut w) = widget.lock() {
                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    button.set_inherited_bg(Some(bgs));
                }
            }
        }
        return;
    }
    if component.tag != "Label" && component.tag != "Text" {
        return;
    }
    if let Some(&bgs) = bg_map.get(&component.id) {
        if let Ok(mut w) = widget.lock() {
            if let Some(label) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>() {
                if label.background_color.is_none() {
                    label.set_inherited_bg(Some(bgs));
                }
            }
        }
    }
}


/// 从伪类属性 map（`:hover`/`:clicked`）中取出颜色字符串。
/// 兼容两种解析形态：`#rrggbb` 会被 tokenizer 解析为 [AttrValue::Color]，
/// 而命名颜色或带引号的值解析为 [AttrValue::String]。返回原始字符串，
/// 交由各 widget 的 `parse_color` 在使用时再解析。
fn pseudo_color(attrs: &HashMap<String, AttrValue>, key: &str) -> Option<String> {
    match attrs.get(key) {
        Some(AttrValue::Color(c)) => Some(c.clone()),
        Some(AttrValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

/// M49·H9（advice §15-3）：该 Button 是否「声明了选中语义却整条没写 `:active` 块」。
///
/// 选中语义 = `active: true` 或 `active-group`（两者任缺其一都不会出现选中态样式）；
/// `:active` 块只要写了任何东西（哪怕只写 `color`）就不算缺。
///
/// 判据与告警输出**解耦成纯函数**：调用点是 `create_widget_inner`（每次整树重建都跑），
/// 把日志捕获引进单测不划算，而这条判据本身（伪类块落在 `active_attributes`、不在 `attributes`）
/// 正是历史上最容易看错的地方，必须可测。
pub(crate) fn lacks_active_block(component: &Component) -> bool {
    let has_active_semantics = get_attr_bool(component, "active").unwrap_or(false)
        || get_attr_string(component, "active-group").is_some();
    has_active_semantics && component.active_attributes.is_empty()
}

/// 「同一 DSL 位置只报一次」的去重登记（见 [`lacks_active_block`]）；`true` = 本位首次、应当输出。
pub(crate) fn should_warn_missing_active(key: &str) -> bool {
    static WARNED: std::sync::OnceLock<Mutex<HashSet<String>>> = std::sync::OnceLock::new();
    let set = WARNED.get_or_init(|| Mutex::new(HashSet::new()));
    let mut guard = set.lock().unwrap_or_else(|e| e.into_inner());
    guard.insert(key.to_string())
}

fn get_attr_border(component: &Component) -> Option<(f32, huiyu_gui_ui::style::color::Color)> {
    
    
    match component.attributes.get("border") {
        Some(AttrValue::Border(width, _style, color)) => {
            let w = match **width {
                AttrValue::Number(n, _) => n,
                _ => return None,
            };
            let c = match &**color {
                AttrValue::Color(c) => parse_color(c),
                AttrValue::String(s) => parse_color(s.as_str()),
                _ => None,
            }?;
            Some((w, c))
        }
        _ => None,
    }
}

/// 解析布局容器盒阴影简写 `box-shadow: "偏移X 偏移Y [模糊] [扩散] [颜色]"`（值为带引号字符串）。
/// - 前导数值 token（可带 `px` 后缀）依次取 offset-x / offset-y / blur / spread，缺省 0；
/// - 首个非数值 token 起为颜色串（`#rgb`/`#rrggbb`/`#rrggbbaa`/`rgb()`/`rgba()`/命名色），缺省半透黑。
/// 未声明 `box-shadow`、或颜色串无法解析 → `None`（零回归：不画阴影、不占用绘制成本）。
fn get_attr_box_shadow(
    component: &Component,
) -> Option<crate::component::widget::layout::BoxShadow> {
    let raw = get_attr_string(component, "box-shadow")?;
    let raw = raw.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("none") {
        return None;
    }
    // 逐个取出前导数值 token，遇首个非数值 token 停手，其余整体作颜色串。
    let mut nums: Vec<f32> = Vec::new();
    let mut color_start: Option<usize> = None;
    for (idx, tok) in raw.split_whitespace().enumerate() {
        let numeric = tok
            .strip_suffix("px")
            .or_else(|| tok.strip_suffix("PX"))
            .unwrap_or(tok)
            .parse::<f32>()
            .is_ok();
        if numeric {
            let cleaned = tok
                .strip_suffix("px")
                .or_else(|| tok.strip_suffix("PX"))
                .unwrap_or(tok);
            nums.push(cleaned.parse::<f32>().unwrap_or(0.0));
        } else {
            color_start = Some(idx);
            break;
        }
    }
    let color_str = match color_start {
        Some(idx) => {
            let mut it = raw.split_whitespace().skip(idx);
            let head = it.next().unwrap_or("");
            let rest = it.collect::<Vec<_>>().join(" ");
            if rest.is_empty() {
                head.to_string()
            } else {
                format!("{} {}", head, rest)
            }
        }
        None => String::new(),
    };
    let color = if color_str.is_empty() {
        huiyu_gui_ui::style::color::Color::rgba(0, 0, 0, 64)
    } else {
        parse_color(&color_str)?
    };
    let get = |i: usize| nums.get(i).copied().unwrap_or(0.0);
    Some(crate::component::widget::layout::BoxShadow {
        offset_x: get(0),
        offset_y: get(1),
        blur: get(2),
        spread: get(3),
        color,
    })
}

// 全仓库唯一的颜色解析实现是 builder::parse_color；此处仅做再导出（re-export），
// 让各 widget 的 `use crate::component::widget::widget_trait::parse_color` 直接复用同一函数，
// 不再另写一份包装函数体。
pub(crate) use crate::ui::builder::parse_color;

// ========== 行模板（List/Tree/Tab）自绘文本的度量与水平对齐 ==========
//
// 这三处的行内文字不走 `Button`/`Label` 组件的排版，而是各自 `render_*_at` 直接摆位置。
// 旧实现用 `text.len() as f32 * font_size * 0.6` 估算字宽：`len()` 是 **UTF-8 字节数**，
// 一个汉字算 3 字节，两个汉字（"查看"）被估成 6×字号×0.6 ≈ 50px，而真实字宽仅约 2×字号，
// 于是居中偏左近 12px、右对齐越界；同一个按钮在通用 `Button` 组件里却是用实测字宽居中的，
// 两条路径观感不一致（"Tree 居中、List 不居中"的错觉即源于此）。

/// 行模板自绘文本的实测宽度（逻辑像素）。
///
/// 优先用渲染器实测 advance（带缓存，与 [`Widget`] 内 `Button` 的
/// `render.get_text_width` 同口径）；渲染器未实现测量（返回 0/非有限值）时回落到
/// 按字符数估算：CJK 按 1.0 字宽、其余按 0.6，与 `List::estimate_child_width` 同口径。
pub(crate) fn row_text_width(render: &dyn Render, text: &str, font_size: f32) -> f32 {
    let measured = render.get_text_width(text, font_size);
    if measured.is_finite() && measured > 0.0 {
        return measured;
    }
    let cjk = text.chars().filter(|c| (*c as u32) > 0x2e80).count() as f32;
    let other = text.chars().count() as f32 - cjk;
    other * font_size * 0.6 + cjk * font_size
}

/// 行模板内 `Label` 文本的水平起点：`center` 按实测字宽在槽内居中、`right` 贴右内缘
/// （留 5px）、其余（含未声明/`left`）左内缩 10px——与旧实现逐像素一致，仅把字宽换成实测值。
pub(crate) fn row_label_text_x(text_width: f32, x: f32, width: f32, h_align: Option<&str>) -> f32 {
    match h_align.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("center") => x + (width - text_width) / 2.0,
        Some("right") => (x + width - text_width - 5.0).max(x),
        _ => x + 10.0,
    }
}

/// 行模板内 `Button` 文本的水平起点：默认居中（与通用 `Button` 一致），
/// 显式 `h-align: left`/`right` 时贴内缘并留 8px 呼吸（同 `Button` 的 `inner_pad`）。
pub(crate) fn row_button_text_x(text_width: f32, x: f32, width: f32, h_align: Option<&str>) -> f32 {
    match h_align.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("left") => x + 8.0,
        Some("right") => (x + width - text_width - 8.0).max(x),
        _ => x + (width - text_width) / 2.0,
    }
}

/// 行模板文本水平对齐规则单测：按实测字宽（而非 UTF-8 字节数）摆位。
#[cfg(test)]
mod row_template_text_tests {
    use super::{row_button_text_x, row_label_text_x};

    /// "查看" 实测约 28px（2×14）；旧的字节估算会算成 6×14×0.6 = 50.4px，居中偏左近 12px。
    #[test]
    fn label_text_x_centers_and_right_aligns_by_measured_width() {
        // 60px 槽内 28px 文字 → 左留白 16，两侧对称
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, Some("center")), 16.0);
        // 大小写/空白不敏感
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, Some(" Center ")), 16.0);
        // right：贴右内缘留 5px
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, Some("right")), 27.0);
        // 未声明 / left：左内缩 10px（保持旧行为）
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, None), 10.0);
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, Some("left")), 10.0);
        // 文字比槽宽时 right 不越到槽左侧外
        assert_eq!(row_label_text_x(80.0, 0.0, 60.0, Some("right")), 0.0);
    }

    /// 按钮默认居中；显式 `h-align` 才贴内缘（旧实现完全忽略该属性）。
    #[test]
    fn button_text_x_defaults_to_center_and_honors_h_align() {
        assert_eq!(row_button_text_x(28.0, 0.0, 60.0, None), 16.0);
        assert_eq!(row_button_text_x(28.0, 0.0, 60.0, Some("center")), 16.0);
        assert_eq!(row_button_text_x(28.0, 0.0, 60.0, Some("left")), 8.0);
        assert_eq!(row_button_text_x(28.0, 0.0, 60.0, Some("right")), 24.0);
        assert_eq!(row_button_text_x(80.0, 0.0, 60.0, Some("right")), 0.0);
    }
}

/// 浮层 `visible` 绑定的状态跃变语义单测（见 [`WidgetRegistry::set_widget_attr`] 的 visible 分支）。
#[cfg(test)]
mod overlay_visible_binding_tests {
    use super::*;
    use crate::component::widget::speed_dial::SpeedDial;

    /// 构造仅含一个 SpeedDial（id=7、默认隐藏）的注册表
    fn registry_with_dial() -> WidgetRegistry {
        let mut reg = WidgetRegistry::new();
        let sd = SpeedDial::new(100.0, 100.0, 56.0);
        reg.insert(7, Arc::new(Mutex::new(Box::new(sd) as Box<dyn Widget>)));
        reg
    }

    /// 浮层 `visible: {{字段}}` 绑定重放：**只在状态跃变时**注册/注销常驻 Overlay。
    /// 绑定重发生在每次事件回调后整体跑一遍，同值重放若仍触碰 Overlay 并置
    /// needs_full_render，就会把每一帧退化成整屏重合成——这正是本用例守住的底线。
    #[test]
    fn visible_binding_acts_only_on_transition() {
        let mut reg = registry_with_dial();

        // 隐藏 → 目标仍隐藏：无 Overlay、无全量渲染请求
        reg.set_widget_attr(7, "visible", "false");
        assert!(!reg.has_overlay());
        assert!(!reg.needs_full_render);

        // 跃变为显示：注册 Overlay 并置 overlay_changed（浮层显隐走半增量合成分支绘制，
        // 与 show_dialog/show_popup/show_float_layout 同口径——刻意不请求整屏全量渲染）。
        reg.set_widget_attr(7, "visible", "true");
        assert!(reg.has_overlay());
        assert!(reg.overlay_changed, "显示跃变应登记 Overlay 变化以触发合成绘制");

        // 同值重复重放：Overlay 仍在，但不再触发任何变化标志
        reg.overlay_changed = false;
        reg.overlay_removed = false;
        reg.needs_full_render = false;
        reg.set_widget_attr(7, "visible", "true");
        assert!(reg.has_overlay());
        assert!(!reg.overlay_changed, "同值重放不应重新登记 Overlay");
        assert!(!reg.needs_full_render, "同值重放不应请求全量渲染");

        // 跃变为隐藏：注销 Overlay
        reg.set_widget_attr(7, "visible", "false");
        assert!(!reg.has_overlay());
    }
}

/// **M20·S1 装饰型 Overlay** 语义单测：零面积 bounds 的条目只负责绘制，不得冒充弹层
/// 去吞基础层的 hover/拖拽（设计器选中框即靠此常驻在画布之上）；有面积的普通 Overlay 行为零回归。
#[cfg(test)]
mod decorative_overlay_tests {
    use super::*;

    /// 构造一条只画不拦的装饰条目（render/click 均为空体，等价于设计器的选中框）。
    fn entry(bounds: (f32, f32, f32, f32)) -> OverlayEntry {
        OverlayEntry {
            source_id: 9001,
            render_fn: Box::new(|_| {}),
            click_fn: Box::new(|_x, _y| false),
            bounds,
        }
    }

    #[test]
    fn zero_area_overlay_does_not_block_base_layer() {
        let mut reg = WidgetRegistry::new();
        reg.register_overlay(entry((-1.0, -1.0, 0.0, 0.0)));
        assert!(reg.has_overlay(), "装饰条目仍是 Overlay（会被 render_overlays 画出）");
        assert!(!reg.has_blocking_overlay(), "零面积 Overlay 不应短路基础层 hover/drag");

        // 有面积的 Overlay 照旧算遮挡（零回归保证）
        reg.register_overlay(entry((10.0, 10.0, 120.0, 40.0)));
        assert!(reg.has_blocking_overlay());
    }
}

/// **片段/ScrollView 内 Select 的搜索链路**：展开后键盘字符必须写进它自己的
/// `filter_text` 并重算 `filtered_indices`，同时把宿主容器标脏（内部件不在顶层
/// `dirty_widgets` 体系里）。
///
/// 回归点：容器缓存的内部件不在注册表 `widgets` 中，只在展开时经
/// `overlay_inner_sources` 登记指针；旧实现只扫顶层 → 展开后打字毫无反应、
/// 下拉不过滤（示例页的 Select 全在 `content_slot` 的 ScrollView 里，必现）。
#[cfg(test)]
mod inner_select_filter_tests {
    use super::*;
    use crate::component::widget::scrollview::ScrollView;
    use crate::component::widget::select::Select;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    /// 装配：ScrollView(id=2, 300x200) 的内容模板是一个 `searchable` 的 Select
    ///（component.id=6001，选项 Apple/Banana/Cherry），并把它按「展开态」登记进
    /// `overlay_inner_sources`（与点击展开后的状态同构）。
    fn registry_with_expanded_inner_select() -> (WidgetRegistry, WidgetPtr) {
        let mut select = Component::new("Select".to_string());
        select.id = 6001;
        select.attributes.insert("searchable".to_string(), AttrValue::Bool(true));
        for (label, value) in [("Apple", "a"), ("Banana", "b"), ("Cherry", "c")] {
            let mut opt = Component::new("Option".to_string());
            opt.attributes.insert("label".to_string(), AttrValue::String(label.to_string()));
            opt.attributes.insert("value".to_string(), AttrValue::String(value.to_string()));
            select.children.push(opt);
        }

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(select));
        let mut reg = WidgetRegistry::new();
        reg.insert(2, Arc::new(Mutex::new(Box::new(sv) as Box<dyn Widget>)));

        // 内部件由 ensure_content_widgets 惰性建出，按模板 id 取指针
        let inner = {
            let host = reg.get(2).expect("宿主 ScrollView 应在顶层 map");
            let w = host.lock().unwrap();
            let sv = w.as_any().downcast_ref::<ScrollView>().expect("顶层件应为 ScrollView");
            sv.find_widget_by_id(6001).expect("内容模板里的 Select 应已建件")
        };
        {
            let mut w = inner.lock().unwrap();
            let s = w.as_any_mut().downcast_mut::<Select>().expect("内部件应为 Select");
            assert!(s.is_filterable, "searchable: true 应映射为 is_filterable");
            s.is_expanded = true;
        }
        reg.overlay_inner_sources.insert(6001, Arc::clone(&inner));
        (reg, inner)
    }

    fn filter_state(inner: &WidgetPtr) -> (String, Vec<usize>) {
        let w = inner.lock().unwrap();
        let s = w.as_any().downcast_ref::<Select>().unwrap();
        (s.filter_text.clone(), s.filtered_indices.clone())
    }

    /// 字符输入：过滤生效 + 宿主容器被标脏 + 登记下拉重注册 + 派发 @input。
    #[test]
    fn char_input_filters_inner_select() {
        let (mut reg, inner) = registry_with_expanded_inner_select();

        let events = reg.handle_char_input('b');

        let (text, filtered) = filter_state(&inner);
        assert_eq!(text, "b", "字符应写进内部 Select 的搜索框");
        assert_eq!(filtered, vec![1], "过滤后应只剩 Banana");
        assert!(reg.dirty_widgets.contains(&2), "内部件不可直接标脏，须反查宿主 ScrollView");
        assert!(reg.pending_overlay_reregister.contains(&6001), "过滤结果变了，下拉需重注册");
        assert_eq!(
            events.iter().filter(|e| e.event_type == crate::event::EventType::Input).count(),
            1,
            "应派发一次 @input（值为过滤串）"
        );
    }

    /// 过滤串变化后下拉能以内部源快照重注册；Escape 收起后注销并清掉源映射
    ///（否则下次展开前的命中会拿到已失效的指针）。
    #[test]
    fn key_event_collapses_and_releases_inner_select() {
        let (mut reg, inner) = registry_with_expanded_inner_select();
        let mods = crate::event::KeyMods::default();

        reg.handle_char_input('a');
        reg.handle_char_input('n');
        assert_eq!(filter_state(&inner).0, "an", "连续字符应累积");
        assert_eq!(filter_state(&inner).1, vec![1]);

        // 内部 Select 不在顶层 widgets，旧实现此处根本建不出下拉
        reg.process_overlay_reregister();
        assert!(reg.has_overlay(), "内部 Select 的过滤结果变化后应能重注册下拉");

        reg.handle_key_event("Escape", mods);
        assert!(
            !inner.lock().unwrap().as_any().downcast_ref::<Select>().unwrap().is_expanded,
            "Escape 应收起下拉"
        );
        reg.process_overlay_reregister();
        assert!(!reg.has_overlay(), "收起后下拉 Overlay 应被注销");
        assert!(!reg.overlay_inner_sources.contains_key(&6001), "收起后应清掉内部源映射");
    }

    /// 点下拉面板外收起：与 Escape 同口径 —— 注销 Overlay、清掉内部源映射、标脏宿主
    /// 并请求整帧重绘（否则主体会停在搜索框/旧选中项上）。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn click_outside_collapses_and_releases_inner_select() {
        let (mut reg, inner) = registry_with_expanded_inner_select();
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(300, 200);

        // 远离 Select 主体与下拉面板的空白处
        reg.handle_mouse_click(2999.0, 2999.0, &mut render);

        assert!(
            !inner.lock().unwrap().as_any().downcast_ref::<Select>().unwrap().is_expanded,
            "点面板外应收起下拉"
        );
        assert!(!reg.overlay_inner_sources.contains_key(&6001), "收起后应清掉内部源映射");
        assert!(reg.needs_full_render, "内部 Select 收起后需整帧重绘以刷新主体");
        assert!(reg.dirty_widgets.contains(&2), "内部件不可直接标脏，须反查宿主 ScrollView");
    }

    /// Backspace 在过滤串非空时逐字回退，回退到空则重新显示全部选项。
    #[test]
    fn backspace_rewidens_inner_filter() {
        let (mut reg, inner) = registry_with_expanded_inner_select();
        let mods = crate::event::KeyMods::default();

        reg.handle_char_input('c');
        assert_eq!(filter_state(&inner).1, vec![2]);

        reg.handle_key_event("Backspace", mods);
        let (text, filtered) = filter_state(&inner);
        assert_eq!(text, "", "退格应清空过滤串");
        assert_eq!(filtered, vec![0, 1, 2], "空过滤串应恢复全部选项");
    }
}

/// 通配版 `with_widget_by_id` 单测：覆写了 `Widget::set_dsl_id` 的组件按 DSL `id:` 被泛型
/// 门面命中并标脏，空 id / 类型不符则不命中。主表路径自方案 C 起已不再依赖覆写（改为
/// `dsl_index` 索引，见同模块 `dsl_index_*` 两条），这组用例保留覆盖「带 `id` 字段」的写法
#[cfg(test)]
mod with_widget_by_id_tests {
    use super::*;
    use crate::component::widget::speed_dial::SpeedDial;

    #[test]
    fn generic_hit_by_dsl_id() {
        let mut reg = WidgetRegistry::new();
        // 模拟 create_widget 统一回填 DSL `id:` 属性
        let mut boxed: Box<dyn Widget> = Box::new(SpeedDial::new(100.0, 100.0, 56.0));
        boxed.set_dsl_id("fab_main");
        reg.insert(7, Arc::new(Mutex::new(boxed)));

        let mut seen = None;
        let hit = reg.with_widget_by_id::<SpeedDial, _>("fab_main", |d| {
            seen = Some(d.dsl_id().to_string());
        });
        assert!(hit, "按 dsl_id 应命中");
        assert_eq!(seen.as_deref(), Some("fab_main"));
        assert!(reg.dirty_widgets.contains(&7), "命中后应标脏宿主 widget");
    }

    #[test]
    fn generic_miss_on_empty_id_or_wrong_id() {
        let mut reg = WidgetRegistry::new();
        let boxed: Box<dyn Widget> = Box::new(SpeedDial::new(0.0, 0.0, 40.0));
        reg.insert(9, Arc::new(Mutex::new(boxed)));
        // 空 id 直接不命中（避免误命中未设 id 的组件）
        assert!(!reg.with_widget_by_id::<SpeedDial, _>("", |_| {}));
        // 组件 dsl_id 为空，任何非空 id 均不命中
        assert!(!reg.with_widget_by_id::<SpeedDial, _>("nope", |_| {}));
    }

    /// M15·C2 装配：Tab(id=1, 600x400) + 单页内联模板直接是叶子 Code(component.id=4242、
    /// `id: "editor_code"`)。走 `add_page_with_template` + 惰性 `build_page_widgets` 真实建件链
    /// （非测试侧手工注入），镜像工厂对 `Tab { TabPage { Code } }` 的产物。
    fn registry_with_page_code() -> WidgetRegistry {
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
        let mut code = Component::new("Code".to_string());
        code.id = 4242;
        code.attributes.insert("id".to_string(), AttrValue::String("editor_code".to_string()));
        code.attributes.insert("text".to_string(), AttrValue::String("fn a() {}".to_string()));
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", code);
        let mut reg = WidgetRegistry::new();
        reg.insert(1, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));
        reg
    }

    /// M15·C2 绑定重放穿透：`set_widget_attr` 的目标 id 不在主注册表（页内子件）时，
    /// 须兜底穿透 Tab → 页内 Code 写属性，并请求整帧重绘（页内件不在脏区体系内）。
    #[test]
    fn set_widget_attr_penetrates_tab_page_child() {
        use crate::component::widget::code::Code;
        let mut reg = registry_with_page_code();

        reg.set_widget_attr(4242, "text", "fn b() {}");

        let hit = reg.with_widget_by_id::<Code, _>("editor_code", |_| {});
        assert!(hit, "页内 Code 应按 dsl_id 可寻址（前置装配生效）");
        // 直接回读子件文本，确认写入确实抵达页内 Code 而非静默丢弃
        let ptr = {
            let tab_ptr = reg.get(1).expect("宿主 Tab 应在顶层 map");
            let w = tab_ptr.lock().unwrap();
            let tab = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>().unwrap();
            tab.find_widget_by_id(4242).expect("应按子件 id 下钻命中")
        };
        {
            let w = ptr.lock().unwrap();
            let c = w.as_any().downcast_ref::<Code>().expect("页内子件应为 Code");
            assert_eq!(c.text, "fn b() {}", "穿透写入应落到页内 Code 的 text");
        }
        assert!(reg.needs_full_render, "页内件改动应请求整帧重绘");
        assert!(reg.dirty_widgets.contains(&1), "宿主 Tab 应被标脏");
    }

    /// M25·V3 绑定重放穿透（顶层 Badge）：Badge 的内容子件不进主注册表，且**不在** ScrollView 内时
    /// 历史上无任何穿透路径（`Badge::set_child_attr` 唯一旧调用点在 ScrollView 的二跳里），
    /// 导致内层 `{{}}`/表达式绑定只登记不下发。本钉住「按子件 id 下发能真的落到内层 Label」。
    #[test]
    fn set_widget_attr_penetrates_top_level_badge_child() {
        use crate::component::widget::badge::Badge;
        use crate::component::widget::label::Label;

        let inner: WidgetPtr = Arc::new(Mutex::new(Box::new(Label::new(16.0, 26.0, "窄面板")) as Box<dyn Widget>));
        let mut badge = Badge::new(10.0, 20.0, 96.0, 34.0);
        badge.value = "2".to_string();
        badge.set_children(vec![(8181, inner.clone())]);
        let mut reg = WidgetRegistry::new();
        reg.insert(77, Arc::new(Mutex::new(Box::new(badge) as Box<dyn Widget>)));

        reg.set_widget_attr(8181, "text", "宽面板");

        {
            let w = inner.lock().unwrap();
            let l = w.as_any().downcast_ref::<Label>().expect("内层子件应为 Label");
            assert_eq!(l.text, "宽面板", "穿透写入应落到顶层 Badge 的内层 Label");
        }
        assert!(reg.dirty_widgets.contains(&77), "宿主 Badge 应被标脏（其 render 连内容一起画）");
        assert!(reg.needs_full_render, "内层文本变更应请求整帧重绘防残影");

        // 零回归：未知 id 仍不得误命中（不得把宿主自身当内容子件改写）
        reg.set_widget_attr(9999, "text", "x");
        {
            let host_ptr = reg.get(77).unwrap();
            let host = host_ptr.lock().unwrap();
            let b = host.as_any().downcast_ref::<Badge>().unwrap();
            assert_eq!(b.content_count(), 1, "未命中不应改变内容子件数量");
        }
    }

    /// M15·C2 命令寻址第三路径：主注册表与插槽 ScrollView 内部都未命中时，
    /// `with_widget_by_id` 应下钻 Tab 页子件执行回调并 `mark_dirty_full` 宿主
    /// （保住设计器 `with_widget_by_id::<Code>("editor_code")` 的查找跳转链）。
    #[test]
    fn with_widget_by_id_hits_tab_page_child() {
        use crate::component::widget::code::Code;
        let mut reg = registry_with_page_code();

        let hit = reg.with_widget_by_id::<Code, _>("editor_code", |c| {
            c.cursor_to(5);
        });
        assert!(hit, "第三路径应按 dsl_id 命中 Tab 页内 Code");
        assert!(reg.dirty_widgets.contains(&1), "命中后应标脏宿主 Tab");
        assert!(reg.needs_full_render, "页内件不在脏区体系，命中后应请求全量渲染");

        // 未登记的 dsl_id 仍不命中（零回归：不得误命中页内件）
        assert!(!reg.with_widget_by_id::<Code, _>("absent_id", |_| {}));
    }

    /// 方案 C：id 索引让「能否按 id 寻址」与组件类型解耦——Label 未覆写 `Widget::dsl_id`
    /// （默认恒为空串，原遍历路径永远命中不了），仅靠构建期登记的 dsl_id → widget_id
    /// 即可被通配门面命中。
    #[test]
    fn dsl_index_addresses_widget_without_id_field() {
        use crate::component::widget::label::Label;
        let mut reg = WidgetRegistry::new();
        reg.insert(41, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "标题")) as Box<dyn Widget>)));
        reg.register_dsl_id("lbl_title", 41);

        assert_eq!(reg.resolve_dsl_id("lbl_title").map(|(id, _)| id), Some(41));
        let mut text = String::new();
        assert!(reg.with_widget_by_id::<Label, _>("lbl_title", |l| text = l.text.clone()));
        assert_eq!(text, "标题", "索引路径应把回调送到同一个 Label 实例");
        assert!(reg.dirty_widgets.contains(&41), "命中后应标脏该 widget");
    }

    /// M62·H22（advice §29-1）：`resolve_dsl_widget_id` 必须与 [`WidgetRegistry::with_widget_by_id`]
    /// 共用同一套寻址口径——主表件与三类宿主内部件都要能拿到**事件派发用的数值 id**。
    ///
    /// 这条断言的意义不在「能不能找到」，而在**找到的那个数就是回调路由表里的键**：页内/内容区
    /// 件的数值 id 由模板节点的 `Component::id` 决定（宿主据此登记 `DialogChild::id` /
    /// `CachedWidget` 键），注入出口若换算错了一位，回调会静默不跑（路由查不到），比报错更难查。
    #[test]
    fn resolve_dsl_widget_id_covers_main_table_and_inner_hosts() {
        use crate::component::widget::dialog::Dialog;
        use crate::component::widget::label::Label;
        use crate::component::widget::scrollview::ScrollView;
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(format!("{dsl} 文本")));
            c
        };

        let mut reg = WidgetRegistry::new();
        // ① 主表件：Label 无 `id` 字段、也未覆写 `dsl_id`，只有构建期登记的索引能命中。
        reg.insert(41, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "标题")) as Box<dyn Widget>)));
        reg.register_dsl_id("lbl_title", 41);
        assert_eq!(reg.resolve_dsl_widget_id("lbl_title"), Some(41), "主表件应回索引里那份数值 id");

        // ③ ScrollView 内容子件：数值 id = 模板节点的 component id（@click 路由登记的正是它）。
        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(mk_label(5150, "slot_label")));
        reg.insert(2, Arc::new(Mutex::new(Box::new(sv) as Box<dyn Widget>)));
        assert_eq!(reg.resolve_dsl_widget_id("slot_label"), Some(5150), "插槽内容件应按下钻命中数值 id");

        // ③ Tab 页内件。
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", mk_label(5152, "page_label"));
        reg.insert(4, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));
        assert_eq!(reg.resolve_dsl_widget_id("page_label"), Some(5152), "页内件应能寻到数值 id");

        // ③ Dialog 内容子件（容器级声明写在宿主节点上，同 M29·G1b 口径）。
        let mut host = Component::new("Dialog".to_string());
        host.children = vec![mk_label(5160, "dlg_ok")];
        let mut dlg = Dialog::new(0.0, 0.0, 400.0, 300.0, "提示");
        dlg.build_content_children(&host, 0.0, 0.0, 400.0, 300.0);
        reg.insert(5, Arc::new(Mutex::new(Box::new(dlg) as Box<dyn Widget>)));
        assert_eq!(reg.resolve_dsl_widget_id("dlg_ok"), Some(5160), "对话框内件应能寻到数值 id");

        // 落空口径：空串与不存在的 id 都回 None（不得 panic、不得误命中未写 id 的件）。
        assert_eq!(reg.resolve_dsl_widget_id(""), None, "空 id 不解析");
        assert_eq!(reg.resolve_dsl_widget_id("absent_id"), None, "未登记的 id 应落空");
    }

    /// 方案 C 的索引生命周期：同名保留先登记者；组件销毁/整表清空时索引同步剔除，
    /// 避免残留条目指向已销毁组件（旧 `WidgetPtr` 被 Arc 挂着 = 幽灵控件）。
    #[test]
    fn dsl_index_follows_widget_lifecycle() {
        use crate::component::widget::label::Label;
        let mut reg = WidgetRegistry::new();
        reg.insert(1, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "a")) as Box<dyn Widget>)));
        reg.insert(2, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "b")) as Box<dyn Widget>)));
        reg.register_dsl_id("dup", 1);
        reg.register_dsl_id("dup", 2); // 同名：先登记者优先
        assert_eq!(reg.resolve_dsl_id("dup").map(|(id, _)| id), Some(1));
        reg.register_dsl_id("", 2); // 空 id 不登记
        assert!(reg.resolve_dsl_id("").is_none(), "空 id 不解析");

        // 局部子树重建：drop_widgets 一并剔除索引
        reg.drop_widgets(&[2]);
        assert!(reg.resolve_dsl_id("dup").is_some(), "先登记者 1 仍在");
        reg.drop_widgets(&[1]);
        assert!(reg.resolve_dsl_id("dup").is_none());

        // 整树清空
        reg.insert(3, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "c")) as Box<dyn Widget>)));
        reg.register_dsl_id("gone", 3);
        reg.clear();
        assert!(reg.resolve_dsl_id("gone").is_none());
    }

    /// 宿主内部件（任意 tag）：ScrollView 内容里的 Label 既无 `id` 字段、也未覆写
    /// `Widget::dsl_id`，仍应按模板 `id:` 被命中——它是容器旁挂的明细（
    /// `Widget::inner_dsl_entries`）交出来的，与组件类型无关。
    /// ScrollView 内容在脏区体系内，命中后标脏宿主即可，不需整帧重绘。
    #[test]
    fn with_widget_by_id_hits_scrollview_content_child() {
        use crate::component::widget::label::Label;
        use crate::component::widget::scrollview::ScrollView;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut label = Component::new("Label".to_string());
        label.id = 5150;
        label.attributes.insert("id".to_string(), AttrValue::String("slot_label".to_string()));
        label.attributes.insert("text".to_string(), AttrValue::String("槽内标题".to_string()));

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(label));
        let mut reg = WidgetRegistry::new();
        reg.insert(2, Arc::new(Mutex::new(Box::new(sv) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("slot_label", |l| text = l.text.clone()),
            "ScrollView 内容子件应按 id 命中"
        );
        assert_eq!(text, "槽内标题", "回调应送到内容里的同一个 Label 实例");
        assert!(reg.dirty_widgets.contains(&2), "命中后应标脏宿主 ScrollView");
        assert!(!reg.needs_full_render, "内容在脏区体系内，无需整帧重绘");
    }

    /// 宿主内部件（任意 tag）：Tab 页里的 Label 同理可命中。页内寻址不再要求组件自己
    /// 覆写 `Widget::dsl_id`（那正是此前“只有 15 类能下钻”的根因），改由 Tab 旁挂明细。
    /// 页内件不在脏区体系内，命中后须整帧重绘。
    #[test]
    fn with_widget_by_id_hits_tab_page_label() {
        use crate::component::widget::label::Label;
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut label = Component::new("Label".to_string());
        label.id = 5152;
        label.attributes.insert("id".to_string(), AttrValue::String("page_label".to_string()));
        label.attributes.insert("text".to_string(), AttrValue::String("页内标题".to_string()));
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", label);
        let mut reg = WidgetRegistry::new();
        reg.insert(4, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("page_label", |l| text = l.text.clone()),
            "Tab 页内 Label 应按 id 命中"
        );
        assert_eq!(text, "页内标题");
        assert!(reg.dirty_widgets.contains(&4), "命中后应标脏宿主 Tab");
        assert!(reg.needs_full_render, "页内件不在脏区体系，命中后应请求全量渲染");
    }

    /// 宿主内部件（任意 tag）：Splitter 面板里的 Label 同理可命中；面板内件不在脏区
    /// 体系内 → 整帧重绘。
    #[test]
    fn with_widget_by_id_hits_splitter_panel_child() {
        use crate::component::widget::label::Label;
        use crate::component::widget::splitter::Splitter;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut label = Component::new("Label".to_string());
        label.id = 5151;
        label.attributes.insert("id".to_string(), AttrValue::String("panel_label".to_string()));
        label.attributes.insert("text".to_string(), AttrValue::String("面板标题".to_string()));
        let mut other = Component::new("Label".to_string());
        other.id = 5153;

        let mut sp = Splitter::new(0.0, 0.0, 600.0, 400.0);
        sp.build_children(&[label, other]);
        let mut reg = WidgetRegistry::new();
        reg.insert(3, Arc::new(Mutex::new(Box::new(sp) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("panel_label", |l| text = l.text.clone()),
            "Splitter 面板子件应按 id 命中"
        );
        assert_eq!(text, "面板标题");
        assert!(reg.dirty_widgets.contains(&3), "命中后应标脏宿主 Splitter");
        assert!(reg.needs_full_render, "面板内件不在脏区体系，命中后应请求全量渲染");
    }

    /// 生命周期：宿主重建内容后旧 id 必须失效。Dialog 每次 `build_content_children` 都会
    /// 先清空 `content_children`，明细随之剔除——不会把已销毁的内部件留在寻址表里。
    #[test]
    fn with_widget_by_id_forgets_inner_child_after_host_rebuild() {
        use crate::component::widget::dialog::Dialog;
        use crate::component::widget::label::Label;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };
        // 内容构建取**宿主节点**（隐式竖排的容器级声明只写在宿主上，M29·G1b）
        let mk_host = |kids: Vec<Component>| {
            let mut c = Component::new("Dialog".to_string());
            c.children = kids;
            c
        };

        let mut dlg = Dialog::new(0.0, 0.0, 400.0, 300.0, "提示");
        dlg.build_content_children(&mk_host(vec![mk_label(5160, "dlg_a", "第一次")]), 0.0, 0.0, 400.0, 300.0);
        let mut reg = WidgetRegistry::new();
        reg.insert(5, Arc::new(Mutex::new(Box::new(dlg) as Box<dyn Widget>)));

        assert!(
            reg.with_widget_by_id::<Label, _>("dlg_a", |_| {}),
            "重建前内容子件应按 id 命中"
        );

        // 宿主重建内容（旧子件被 drop）：替换为新 id 的子件
        if let Some(ptr) = reg.widgets.get(&5).cloned() {
            if let Ok(mut w) = ptr.lock() {
                if let Some(d) = w.as_any_mut().downcast_mut::<Dialog>() {
                    d.build_content_children(&mk_host(vec![mk_label(5161, "dlg_b", "第二次")]), 0.0, 0.0, 400.0, 300.0);
                }
            }
        }

        assert!(
            !reg.with_widget_by_id::<Label, _>("dlg_a", |_| panic!("旧 id 不应再命中")),
            "重建后旧 id 应失效（明细随宿主内容一起清空）"
        );
        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("dlg_b", |l| text = l.text.clone()),
            "重建后的新 id 应可命中"
        );
        assert_eq!(text, "第二次");
    }

    /// 工厂臂应消费 Dialog 的 `name:`：DSL 写 `name: "xxx"` 后 `create_widget` 把它落到
    /// `Dialog::name`（按名显隐的前提）。同时验证无 `name` 时保持空串（零回归）。
    #[test]
    fn create_widget_reads_dialog_name() {
        use crate::component::widget::dialog::Dialog;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"Dialog { name: "confirm_dlg" title: "提示" width: 400px height: 300px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let w = ptr.lock().unwrap();
        let d = w.as_any().downcast_ref::<Dialog>().expect("应建出 Dialog");
        assert_eq!(d.name, "confirm_dlg", "DSL name 应落到 Dialog.name");
        assert_eq!(d.title, "提示");

        // 未写 name 时为空串：不影响既有按 ui_name/按第一个的寻址口径
        let comps2 = parse_layout(r#"Dialog { title: "无名字" width: 400px height: 300px }"#);
        let layouts2 = huiyu_gui_ui::tree::locate::locate(&comps2);
        let ptr2 = crate::component::widget::widget_trait::create_widget(&comps2[0], &layouts2[0], 1.0).unwrap();
        let w2 = ptr2.lock().unwrap();
        assert_eq!(w2.as_any().downcast_ref::<Dialog>().unwrap().name, "", "未写 name 应为空串");
    }

    /// 按名定位 Dialog 后 show/hide/toggle 只作用于同名实例：验证 `find_dialog_id_by_name`
    /// + registry 的 show_dialog/hide_dialog/toggle_dialog 协同（按名开关的核心链路）。
    #[test]
    fn find_dialog_by_name_show_hide_toggle() {
        use crate::component::widget::dialog::Dialog;

        let mut da = Dialog::new(0.0, 0.0, 400.0, 300.0, "A");
        da.name = "dlg_a".to_string();
        let mut db = Dialog::new(0.0, 0.0, 400.0, 300.0, "B");
        db.name = "dlg_b".to_string();

        let mut reg = WidgetRegistry::new();
        reg.insert(1, Arc::new(Mutex::new(Box::new(da) as Box<dyn Widget>)));
        reg.insert(2, Arc::new(Mutex::new(Box::new(db) as Box<dyn Widget>)));

        let visible = |reg: &WidgetRegistry, id: u64| {
            reg.widgets.get(&id).unwrap().lock().unwrap()
                .as_any().downcast_ref::<Dialog>().unwrap().is_visible
        };

        // 按名命中：dlg_b → id 2（而非第一个 dlg_a）
        assert_eq!(reg.find_dialog_id_by_name("dlg_b"), Some(2), "应按 name 命中对应实例");
        assert_eq!(reg.find_dialog_id_by_name("missing"), None, "不存在的 name 应返回 None");

        // 只显示 dlg_b：A 保持隐藏
        reg.show_dialog(2);
        assert!(!visible(&reg, 1), "未指定的 dlg_a 不应被打开");
        assert!(visible(&reg, 2), "dlg_b 应已显示");

        // toggle：可见 → 隐藏
        reg.toggle_dialog(2);
        assert!(!visible(&reg, 2), "toggle 后 dlg_b 应隐藏");
        // 再 toggle：隐藏 → 显示
        reg.toggle_dialog(2);
        assert!(visible(&reg, 2), "再次 toggle 后 dlg_b 应显示");

        // hide：显式关闭
        reg.hide_dialog(2);
        assert!(!visible(&reg, 2), "hide_dialog 后 dlg_b 应隐藏");
    }

    /// 生命周期·切页：Tab 的明细覆盖**全部页**（[`TabControl::page_search_order`]），
    /// 故切页并不会让「旧页的 id」失效——两页都会建件且都可寻址。真正变化的是
    /// **同 id 多页时的命中优先级**：切到哪页就命中哪页的实例。本测用两页共享同一
    /// `id: "tpl_label"` 钉住这一口径（切页前命中页 A、切页后命中页 B）。
    #[test]
    fn with_widget_by_id_follows_active_tab_page() {
        use crate::component::widget::label::Label;
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String("tpl_label".to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };

        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", mk_label(5170, "页A正文"));
        tab.add_page_with_template("B", mk_label(5171, "页B正文"));
        // 第三页用不冲突的 id，用来验证「非当前页也可寻址」这条契约
        let mut c = Component::new("Label".to_string());
        c.id = 5172;
        c.attributes
            .insert("id".to_string(), AttrValue::String("page_c_only".to_string()));
        c.attributes
            .insert("text".to_string(), AttrValue::String("页C正文".to_string()));
        tab.add_page_with_template("C", c);
        let mut reg = WidgetRegistry::new();
        reg.insert(6, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));

        // 默认选中页 0：同 id 先命中页 A 的实例
        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("tpl_label", |l| text = l.text.clone()),
            "切页前应能按 id 命中当前页 A 的子件"
        );
        assert_eq!(text, "页A正文", "同 id 多页时应优先命中可见页（页 A）");
        assert!(
            reg.with_widget_by_id::<Label, _>("page_c_only", |_| {}),
            "非当前页（页 C）的子件也应可寻址"
        );

        // 切到页 B
        if let Some(ptr) = reg.widgets.get(&6).cloned() {
            if let Ok(mut w) = ptr.lock() {
                if let Some(t) = w.as_any_mut().downcast_mut::<TabControl>() {
                    t.select_page(1);
                }
            }
        }

        // 切页后：同一 id 改为命中页 B 的实例（旧页 A 实例不再被选中）
        let mut text_after = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("tpl_label", |l| text_after = l.text.clone()),
            "切页后应能按 id 命中新当前页 B 的子件"
        );
        assert_eq!(text_after, "页B正文", "切页后同 id 应改命中新可见页（页 B）");

        // 关键：切页**不会**销毁其它页的子件，故页 C 的唯一 id 依然命中
        let mut text_c = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("page_c_only", |l| text_c = l.text.clone()),
            "切页后被切走的页 C 仍可寻址（明细覆盖全部页）"
        );
        assert_eq!(text_c, "页C正文");
        assert!(reg.needs_full_render, "页内件命中后应请求整帧重绘");
    }

    /// 生命周期·销毁：真正让页内 id 失效的是**页被移除**（`detach_page` 把 `TabPage`
    /// 连同其 `content_dsl_ids` 明细一起 drop），而非切页。移除后旧 id 不再命中，
    /// 其余页的 id 不受影响。
    #[test]
    fn with_widget_by_id_forgets_page_children_after_page_detached() {
        use crate::component::widget::label::Label;
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };

        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", mk_label(5172, "page_a", "页A正文"));
        tab.add_page_with_template("B", mk_label(5173, "page_b", "页B正文"));
        let mut reg = WidgetRegistry::new();
        reg.insert(7, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));

        assert!(reg.with_widget_by_id::<Label, _>("page_a", |_| {}), "移除前页 A 子件应命中");
        assert!(reg.with_widget_by_id::<Label, _>("page_b", |_| {}), "移除前页 B 子件应命中");

        // 移除页 A（拆出为独立窗的数据入口）：页对象 drop，明细随之删除
        if let Some(ptr) = reg.widgets.get(&7).cloned() {
            if let Ok(mut w) = ptr.lock() {
                if let Some(t) = w.as_any_mut().downcast_mut::<TabControl>() {
                    t.detach_page(0);
                }
            }
        }

        assert!(
            !reg.with_widget_by_id::<Label, _>("page_a", |_| panic!("已移除页的 id 不应再命中")),
            "页被移除后旧 id 应失效"
        );
        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("page_b", |l| text = l.text.clone()),
            "其余页的 id 不应受移除影响"
        );
        assert_eq!(text, "页B正文");
    }

    /// 生命周期·换内容：ScrollView 换内容模板（`set_content_template`）会清空子件缓存，
    /// 明细随之清空——旧 id 失效、新 id 命中。内容在脏区体系内，命中后只需标脏宿主。
    #[test]
    fn with_widget_by_id_forgets_content_child_after_scrollview_rebuild() {
        use crate::component::widget::label::Label;
        use crate::component::widget::scrollview::ScrollView;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(mk_label(5174, "content_old", "旧内容")));
        let mut reg = WidgetRegistry::new();
        reg.insert(8, Arc::new(Mutex::new(Box::new(sv) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("content_old", |l| text = l.text.clone()),
            "换内容前旧 id 应命中"
        );
        assert_eq!(text, "旧内容");

        // 换内容模板：cached_widgets 被清空，旧明细一并失效
        if let Some(ptr) = reg.widgets.get(&8).cloned() {
            if let Ok(mut w) = ptr.lock() {
                if let Some(s) = w.as_any_mut().downcast_mut::<ScrollView>() {
                    s.set_content_template(Some(mk_label(5175, "content_new", "新内容")));
                }
            }
        }

        assert!(
            !reg.with_widget_by_id::<Label, _>("content_old", |_| panic!("旧内容 id 不应再命中")),
            "换内容后旧 id 应失效"
        );
        let mut text_new = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("content_new", |l| text_new = l.text.clone()),
            "换内容后新 id 应可命中"
        );
        assert_eq!(text_new, "新内容");
        assert!(!reg.needs_full_render, "内容在脏区体系内，无需整帧重绘");
    }

    /// 生命周期·重建面板：Splitter 重建子件（`build_children`）会先清空
    /// `children`/`containers`，明细随之清空——旧 id 失效、新 id 命中。
    #[test]
    fn with_widget_by_id_forgets_panel_child_after_splitter_rebuild() {
        use crate::component::widget::label::Label;
        use crate::component::widget::splitter::Splitter;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };

        let mut sp = Splitter::new(0.0, 0.0, 600.0, 400.0);
        sp.build_children(&[mk_label(5176, "panel_old", "旧面板")]);
        let mut reg = WidgetRegistry::new();
        reg.insert(9, Arc::new(Mutex::new(Box::new(sp) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("panel_old", |l| text = l.text.clone()),
            "重建前旧 id 应命中"
        );
        assert_eq!(text, "旧面板");

        // 重建面板（旧子件被 drop）
        if let Some(ptr) = reg.widgets.get(&9).cloned() {
            if let Ok(mut w) = ptr.lock() {
                if let Some(s) = w.as_any_mut().downcast_mut::<Splitter>() {
                    s.build_children(&[mk_label(5177, "panel_new", "新面板")]);
                }
            }
        }

        assert!(
            !reg.with_widget_by_id::<Label, _>("panel_old", |_| panic!("旧面板 id 不应再命中")),
            "重建后旧 id 应失效"
        );
        let mut text_new = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("panel_new", |l| text_new = l.text.clone()),
            "重建后新 id 应可命中"
        );
        assert_eq!(text_new, "新面板");
    }
}

/// M15 A2 拖拽总线集成单测：验证 `WidgetRegistry` 驱动 `DragCoordinator` 的跨组件落点命中
/// 与事件路由（DragStart/End → 源，DragOver/Drop → 落点），以及无 draggable 源时的零回归。
#[cfg(test)]
mod dnd_bus_tests {
    use super::*;
    use crate::component::widget::label::Label;

    /// 在注册表中放置一个可控矩形的 Label（供拖拽源/落点命中）。
    fn place(reg: &mut WidgetRegistry, id: u64, x: f32, y: f32, w: f32, h: f32) {
        let mut boxed: Box<dyn Widget> = Box::new(Label::new(x, y, ""));
        boxed.set_size(w, h);
        reg.insert(id, Arc::new(Mutex::new(boxed)));
    }

    #[test]
    fn cross_target_drag_dispatches_over_and_drop_to_target() {
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 50.0, 50.0); // 源矩形
        place(&mut reg, 2, 200.0, 0.0, 80.0, 80.0); // 落点矩形
        reg.set_drag_caps(1, true, false); // id1 可拖拽源
        reg.set_drag_caps(2, false, true); // id2 放置落点

        // 按下源中心 → 进入待拖
        reg.drag_begin_at(25.0, 25.0);
        assert_eq!(reg.drag_source(), Some(1));
        // 阈值内微动不起拖
        assert!(reg.drag_move_events(27.0, 25.0).is_empty());
        // 越阈值移到落点上方 → DragStart（路由到源）
        let evs = reg.drag_move_events(230.0, 20.0);
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0].event_type, EventType::DragStart);
        assert_eq!(evs[0].widget_id, 1);
        // 继续在落点上移动 → DragOver 路由到落点 id2
        let evs = reg.drag_move_events(240.0, 30.0);
        assert_eq!(evs[0].event_type, EventType::DragOver);
        assert_eq!(evs[0].widget_id, 2);
        // 落点上释放 → Drop 路由到落点 id2
        let evs = reg.drag_release_events(240.0, 30.0);
        assert_eq!(evs[0].event_type, EventType::Drop);
        assert_eq!(evs[0].widget_id, 2);
        assert_eq!(reg.drag_source(), None);
    }

    #[test]
    fn drag_release_off_target_emits_dragend_to_source() {
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 50.0, 50.0);
        reg.set_drag_caps(1, true, false);
        reg.drag_begin_at(25.0, 25.0);
        let evs = reg.drag_move_events(300.0, 300.0);
        assert_eq!(evs[0].event_type, EventType::DragStart);
        // 空白处释放 → DragEnd 路由到源 id1
        let evs = reg.drag_release_events(300.0, 300.0);
        assert_eq!(evs[0].event_type, EventType::DragEnd);
        assert_eq!(evs[0].widget_id, 1);
    }

    #[test]
    fn no_draggable_source_keeps_bus_idle() {
        // 零回归保证：未声明 draggable 的组件，按下不进入拖拽，后续移动不产生任何 DnD 事件
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 5, 0.0, 0.0, 50.0, 50.0);
        reg.drag_begin_at(25.0, 25.0);
        assert!(reg.drag_move_events(300.0, 300.0).is_empty());
        assert!(reg.drag_release_events(300.0, 300.0).is_empty());
    }

    #[test]
    fn runtime_draggable_attr_flips_cap() {
        // A3 运行期双路径：draggable/drop-target 经 set_widget_attr 拦截写入能力位，无需组件识别该属性
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 50.0, 50.0);
        place(&mut reg, 2, 200.0, 0.0, 80.0, 80.0);
        reg.set_widget_attr(1, "draggable", "true");
        reg.set_widget_attr(2, "drop-target", "true");
        reg.drag_begin_at(25.0, 25.0);
        assert_eq!(reg.drag_source(), Some(1));
        let evs = reg.drag_move_events(240.0, 40.0);
        assert_eq!(evs[0].event_type, EventType::DragStart);
        assert_eq!(reg.drag_target(), Some(2));
    }

    /// A3 行级协议端到端：List 既是行级拖拽源（DragStart 携源行索引）又是行级落点
    /// （DragOver/Drop 携插入索引，覆盖为落点位置）。
    #[test]
    fn list_row_drag_carries_source_and_target_item_index() {
        use crate::component::widget::list::List;
        let mut reg = WidgetRegistry::new();
        let mut list = List::new(0.0, 0.0, 100.0, 100.0);
        list.set_data(vec![
            "A".to_string(),
            "B".to_string(),
            "C".to_string(),
            "D".to_string(),
        ]);
        list.item_height = 25.0;
        let id = 10u64;
        reg.insert(id, Arc::new(Mutex::new(Box::new(list) as Box<dyn Widget>)));
        reg.set_drag_caps(id, true, true); // 既是源又是落点

        // 按下第二行中心（y=37 → 行1）
        reg.drag_begin_at(50.0, 37.0);
        assert_eq!(reg.drag_source(), Some(id));
        // 越阈值移到行2（y=62）→ DragStart，widget_id=源，item_index=源行 1
        let evs = reg.drag_move_events(50.0, 62.0);
        let start = evs.iter().find(|e| e.event_type == EventType::DragStart).expect("dragstart");
        assert_eq!(start.widget_id, id);
        assert_eq!(start.item_index, Some(1));
        // 继续同点移动 → Active，DragOver 路由到落点，item_index 覆盖为插入位 2
        let evs = reg.drag_move_events(50.0, 62.0);
        let over = evs.iter().find(|e| e.event_type == EventType::DragOver).expect("dragover");
        assert_eq!(over.widget_id, id);
        assert_eq!(over.item_index, Some(2));
        // 行2 处释放 → Drop 路由到落点，插入位 2
        let evs = reg.drag_release_events(50.0, 62.0);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop");
        assert_eq!(drop.widget_id, id);
        assert_eq!(drop.item_index, Some(2));
        assert_eq!(reg.drag_source(), None);
    }

    /// 行级几何直接校验：drop_index_at 夹到 0..=count，drag_insert_rect 与绘制几何一致，
    /// drag_edge_scroll 仅下边缘（内容溢出时）步进。
    #[test]
    fn list_insert_geometry_and_edge_scroll() {
        use crate::component::widget::list::List;
        let mut list = List::new(0.0, 100.0, 100.0, 100.0);
        list.item_height = 25.0;
        list.set_item_count(8); // 总高 200 > 100 → 溢出，可向下自动滚动

        // 插入位 2 的指示线 y = 100 + 2*25 - 1 = 149
        let (_x, y, w, h) = list.drag_insert_rect(2).expect("insert rect");
        assert_eq!(y, 149.0);
        assert_eq!(w, 100.0);
        assert_eq!(h, 2.0);
        // 命中 (50, 162.5) → 相对行 2.5 → floor 2
        assert_eq!(list.drop_index_at(50.0, 162.5), Some(2));
        // 越出 List 矩形（上/下）→ 非落点，返回 None
        assert_eq!(list.drop_index_at(50.0, 50.0), None);
        assert_eq!(list.drop_index_at(50.0, 999.0), None);
        // 下边缘（y=199）→ 步进 item_height
        assert!(list.drag_edge_scroll(50.0, 199.0));
        assert_eq!(list.scroll_offset, 25.0);
        // 上边缘（y=101）→ 向上步进回到顶部
        assert!(list.drag_edge_scroll(50.0, 101.0));
        assert_eq!(list.scroll_offset, 0.0);
        // 已在顶部再按上边缘 → 不再滚（返回 false）
        assert!(!list.drag_edge_scroll(50.0, 101.0));
        assert_eq!(list.scroll_offset, 0.0);
    }

    /// M15·C1 场景镜像（设计器组件箱 → 画布预览落点）的行数据载体：
    /// 走 `FieldGettable` blanket impl 进 `List.data`，与 designer 侧 `PaletteItem` 同形。
    #[derive(Clone)]
    struct PaletteLike {
        value: String,
        tag: String,
    }

    impl crate::component::widget::list::FieldGettable for PaletteLike {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            match name {
                "value" => Some(huiyu_gui_common::Value::String(self.value.clone())),
                "tag" => Some(huiyu_gui_common::Value::String(self.tag.clone())),
                _ => None,
            }
        }
    }

    /// M15·C1 端到端：List 行（源，仅 `draggable`）拖到**另一个**声明 `drop-target` 的组件
    /// （如 `preview_slot`）→ `Drop` 路由到落点、携源行索引与**可 downcast 回原结构体**的载荷；
    /// 因源≠落点，框架不自动接管（不入模型回写队、不触发文字插入），全权交应用侧 `@drop`。
    #[test]
    fn list_row_to_foreign_target_carries_struct_payload_without_takeover() {
        use crate::component::widget::list::List;
        let mut reg = WidgetRegistry::new();
        let mut list = List::new(0.0, 0.0, 100.0, 100.0);
        list.set_data(vec![
            PaletteLike { value: "按钮 Button".to_string(), tag: "Button".to_string() },
            PaletteLike { value: "标签 Label".to_string(), tag: "Label".to_string() },
        ]);
        list.item_height = 25.0;
        reg.insert(10, Arc::new(Mutex::new(Box::new(list) as Box<dyn Widget>)));
        reg.set_drag_caps(10, true, false); // 源：只声明 draggable（与设计器组件箱一致）
        place(&mut reg, 20, 300.0, 0.0, 160.0, 200.0); // 外部落点（如 preview_slot）
        reg.set_drag_caps(20, false, true);

        reg.drag_begin_at(50.0, 37.0); // 行 1「标签 Label」
        assert_eq!(reg.drag_source(), Some(10));
        let _ = reg.drag_move_events(320.0, 40.0);
        let evs = reg.drag_release_events(320.0, 40.0);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop");
        // 路由到落点，而非源
        assert_eq!(drop.widget_id, 20);
        assert_eq!(drop.source_index, Some(1));
        assert_eq!(drop.item_data.as_deref(), Some("标签 Label"));
        let payload = drop
            .item_data_any
            .as_ref()
            .and_then(|a| a.downcast_ref::<PaletteLike>())
            .expect("载荷可 downcast 回行结构体");
        assert_eq!(payload.tag, "Label");
        // 未同源接管：无模型回写队；落点非文本组件也不会被插入文字
        assert!(reg.take_dnd_reorder().is_none());
        // 源 List 自身数据不受影响（跨组件放置是「复制」语义，是否删源由应用侧决定）
        let src = reg.get(10).unwrap();
        let guard = src.lock().unwrap();
        let texts = (0..2)
            .map(|i| guard.hit_drag_item(50.0, 12.5 + i as f32 * 25.0).map(|(_, t, _)| t))
            .collect::<Vec<_>>();
        assert_eq!(texts, vec![Some("按钮 Button".to_string()), Some("标签 Label".to_string())]);
    }

    // ===== M15·C3 常驻层把手：拖它排出「改停靠位 / 改条带厚度」请求，并由框架落地改表 =====

    /// 拖 rail 上的把手（仅声明 `layer-dock`，不再写 `draggable`）到窗口另一侧松手：
    /// 总线排出带释放点的 [`LayerDragRequest`]，app 侧入口 [`super::persistent_layer::apply_layer_drag`]
    /// 据该点就近定边→ 该常驻层换到右边停靠（厚度沿用现值）。
    #[test]
    fn layer_handle_drag_queues_move_request_and_reanchors_layer() {
        use crate::ui::persistent_layer::{self as pl, Dock, LayerAnchor, LayerHandleMode};
        let name = "ui/c3-handle-move";
        pl::set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));

        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 48.0, 600.0); // rail 条带上的把手
        reg.set_layer_handle(1, name, LayerHandleMode::Move);

        // 登记把手自带可拖位：无需再重复声明 draggable
        reg.drag_begin_at(10.0, 100.0);
        assert_eq!(reg.drag_source(), Some(1));
        // 阈值内微动不起拖，也就排不出改锚请求
        assert!(reg.drag_move_events(12.0, 102.0).is_empty());
        let _ = reg.drag_move_events(700.0, 300.0); // 越阈值 → Active
        assert!(reg.take_dnd_layer().is_none(), "拖拽中不应提前排出请求");

        let _ = reg.drag_release_events(700.0, 300.0);
        let req = reg.take_dnd_layer().expect("把手拖放收尾应排出请求");
        assert_eq!(req.ui_name, name);
        assert_eq!(req.mode, LayerHandleMode::Move);
        assert_eq!((req.x, req.y), (700.0, 300.0));

        // 落地：改全局停靠表（app 层拿到真窗口尺寸后干同样的事）
        assert!(pl::apply_layer_drag(&req, 800.0, 600.0));
        assert_eq!(pl::anchor_of(name), Some(LayerAnchor::edge(Dock::Right(48.0))));
    }

    /// 在把手上按下未起拖（普通点击）→ 不排出请求：rail 按钮的 @click 导航语义不被拖拽吃掉。
    #[test]
    fn plain_click_on_handle_queues_nothing() {
        use crate::ui::persistent_layer::{self as pl, Dock, LayerAnchor, LayerHandleMode};
        let name = "ui/c3-handle-click";
        pl::set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 48.0, 600.0);
        reg.set_layer_handle(1, name, LayerHandleMode::Move);

        reg.drag_begin_at(10.0, 100.0);
        let _ = reg.drag_move_events(12.0, 102.0); // 未越阈值
        let _ = reg.drag_release_events(12.0, 102.0);
        assert!(reg.take_dnd_layer().is_none());
        assert_eq!(pl::anchor_of(name), Some(LayerAnchor::edge(Dock::Left(48.0))));
    }

    /// 运行期双路径（ReadMe §11.3）：`layer-strip` 经 `set_widget_attr` 拦截也能登记把手，
    /// 拖它松手排出 Resize 语义 → 只改条带厚度、不换停靠边。
    #[test]
    fn runtime_layer_strip_attr_registers_resize_handle_and_resizes_layer() {
        use crate::ui::persistent_layer::{self as pl, Dock, LayerAnchor, LayerHandleMode};
        let name = "ui/c3-handle-strip";
        pl::set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 48.0, 600.0);
        reg.set_widget_attr(1, "layer-strip", name); // 运行期绑定路径

        reg.drag_begin_at(10.0, 100.0);
        assert_eq!(reg.drag_source(), Some(1));
        let _ = reg.drag_move_events(120.0, 100.0);
        let _ = reg.drag_release_events(120.0, 100.0);
        let req = reg.take_dnd_layer().expect("strip 把手应排出 Resize 请求");
        assert_eq!(req.mode, LayerHandleMode::Resize);

        assert!(pl::apply_layer_drag(&req, 800.0, 600.0));
        assert_eq!(pl::anchor_of(name), Some(LayerAnchor::edge(Dock::Left(120.0))), "只该改厚度不该换边");
    }
}

/// M15·C0 容器**内层子件**在拖拽总线里可寻址单测。
///
/// 示例页整段内容注入 `content_slot` ScrollView，其内层 List/Tree/Tab 不在主注册表顶层 map，
/// 历史上声明的 `draggable`/`drop-target` 既登记不上、也按 id 取不到（起不了拖、收不到落）。
/// 这里以「ScrollView 内容 = 一个 List」镜像该结构，锁住内层起拖、同源接管、外部落点派发
/// 与滚动偏移折算（含嵌套容器偏移累加）。
#[cfg(test)]
mod dnd_inner_tests {
    use super::*;
    use crate::component::widget::list::List;
    use crate::component::widget::scrollview::ScrollView;
    use huiyu_gui_ui::tree::tokenizer::Component as Cmp;

    /// 宿主 ScrollView 的注册表 id
    const SV: u64 = 1;
    /// 内层 List 的 component id（不在顶层 map，靠 `dnd_inner_find` 下钻取得）
    const INNER: u64 = 2;

    /// 装入「ScrollView(10,20,200x300) + 内容模板直接是 List(id=INNER)」的注册表。
    ///
    /// 内容模板取叶子 List（不走 VLayout 自然高度推算），其位置即容器原点 (10,20)、
    /// 尺寸为 (inner_width=190, 300)，故无需渲染也有确定几何；行高在寻址后补写。
    fn registry_inner_list() -> WidgetRegistry {
        let mut scroll = ScrollView::new(10.0, 20.0, 200.0, 300.0);
        let mut list = Cmp::new("List".to_string());
        list.id = INNER;
        scroll.set_content_template(Some(list));
        let mut reg = WidgetRegistry::new();
        reg.insert(SV, Arc::new(Mutex::new(Box::new(scroll) as Box<dyn Widget>)));
        let ptr = reg
            .get_any(INNER)
            .expect("内层 List 应按 component id 寻址到")
            .0;
        {
            let mut w = ptr.lock().unwrap();
            let inner = w
                .as_any_mut()
                .downcast_mut::<List>()
                .expect("内层子件应为 List");
            inner.set_data(vec![
                "A".to_string(),
                "B".to_string(),
                "C".to_string(),
                "D".to_string(),
            ]);
            inner.item_height = 25.0;
        }
        reg
    }

    /// 逐行读回行文本（走公开行级协议，坐标为组件自身空间）。
    fn inner_rows(reg: &WidgetRegistry, top: f32) -> Vec<String> {
        let ptr = reg.get_any(INNER).expect("内层 List 应可寻址").0;
        let w = ptr.lock().unwrap();
        (0..4)
            .map(|i| {
                w.hit_drag_item(15.0, top + (i as f32 + 0.5) * 25.0)
                    .map(|(_, text, _)| text)
                    .unwrap_or_default()
            })
            .collect()
    }

    /// 内层 id 能被按 id 解析，且顶层/未知名各自折算量与未命中语义正确。
    #[test]
    fn inner_id_resolves_through_host_with_offset() {
        let reg = registry_inner_list();
        let (ptr, (dx, dy)) = reg.get_any(INNER).expect("内层子件应可寻址");
        assert_eq!((dx, dy), (0.0, 0.0), "未滚动时折算量应为 0");
        let (x, y) = ptr.lock().unwrap().get_position();
        assert_eq!((x, y), (10.0, 20.0), "内层叶子应落在容器原点");
        // 顶层组件折算量恒为 0；未注册 id 不命中（不得误命中内层）
        assert_eq!(reg.get_any(SV).unwrap().1, (0.0, 0.0));
        assert!(reg.get_any(999).is_none());
    }

    /// 端到端：内层 List 只声明 `draggable` 即得行级源 + 自身落点（同源默认落点位由
    /// `dnd_self_target_default` 补上），拖行换序由框架自动接管并入队模型回写。
    #[test]
    fn inner_list_source_takeover_reorders_and_queues_writeback() {
        let mut reg = registry_inner_list();
        reg.set_drag_caps(INNER, true, false); // 仅声明 draggable（镜像示例页写法）

        // 行 1（B）中心：内容空间 y=57.5（List 顶 20 + 1.5*25），未滚动即窗口同坐标
        reg.drag_begin_at(15.0, 57.5);
        assert_eq!(reg.drag_source(), Some(INNER), "起拖源应为内层 List 的 id");
        let evs = reg.drag_move_events(15.0, 112.5);
        let start = evs
            .iter()
            .find(|e| e.event_type == EventType::DragStart)
            .expect("dragstart");
        assert_eq!(start.widget_id, INNER);
        assert_eq!(start.item_index, Some(1));
        // 同点再动 → Active，DragOver 路由到内层落点并携插入位 3
        let evs = reg.drag_move_events(15.0, 112.5);
        let over = evs
            .iter()
            .find(|e| e.event_type == EventType::DragOver)
            .expect("dragover");
        assert_eq!(over.widget_id, INNER);
        assert_eq!(over.item_index, Some(3));

        let evs = reg.drag_release_events(15.0, 112.5);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop");
        assert_eq!(drop.widget_id, INNER);
        assert_eq!(drop.item_index, Some(3));
        assert_eq!(drop.source_index, Some(1));
        // 组件内已换新序，且重排结果入队供 app 层回写 View 模型
        assert_eq!(inner_rows(&reg, 20.0), vec!["A", "C", "B", "D"]);
        assert_eq!(reg.take_dnd_reorder(), Some((INNER, 1, 2)));
    }

    /// 偏移折算：宿主滚动 30px 后，同一行的窗口坐标上移 30px，起拖仍应命中该行
    /// （内层子件自身空间坐标 = 窗口坐标 + 滚动偏移，与 `drag_inner_hit` 同约定）。
    #[test]
    fn inner_hit_folds_host_scroll_offset() {
        let mut reg = registry_inner_list();
        {
            let sv = reg.get(SV).expect("宿主应在顶层 map");
            let mut w = sv.lock().unwrap();
            let scroll = w
                .as_any_mut()
                .downcast_mut::<ScrollView>()
                .expect("宿主应为 ScrollView");
            scroll.scroll_offset = 30.0;
        }
        // 折算量随宿主滚动变化（几何/命中都经它回算）
        assert_eq!(reg.get_any(INNER).unwrap().1, (0.0, 30.0));
        reg.set_drag_caps(INNER, true, false);

        // 行 1 中心原为 57.5，滚动 30 后屏幕坐标 27.5
        reg.drag_begin_at(15.0, 27.5);
        assert_eq!(reg.drag_source(), Some(INNER));
        let evs = reg.drag_move_events(15.0, 27.5 + 6.0);
        let start = evs
            .iter()
            .find(|e| e.event_type == EventType::DragStart)
            .expect("dragstart");
        assert_eq!(start.item_index, Some(1), "屏幕坐标应按滚动偏移折算回内容空间");
    }

    /// 跨组件拖放到内层：源为顶层另一 List，落点是内层 List（只声明 `drop-target`）→
    /// `Drop` 路由到内层 id、携插入位；源≠落点故框架不接管（不入回写队、不改任何数据）。
    #[test]
    fn foreign_source_drops_on_inner_target_without_takeover() {
        let mut reg = registry_inner_list();
        let mut src = List::new(300.0, 0.0, 100.0, 100.0);
        src.set_data(vec!["X".to_string(), "Y".to_string(), "Z".to_string()]);
        src.item_height = 25.0;
        reg.insert(10, Arc::new(Mutex::new(Box::new(src) as Box<dyn Widget>)));
        reg.set_drag_caps(10, true, false);
        reg.set_drag_caps(INNER, false, true); // 内层只作落点

        reg.drag_begin_at(350.0, 37.0); // 源行 1「Y」
        assert_eq!(reg.drag_source(), Some(10));
        let _ = reg.drag_move_events(15.0, 57.5);
        let evs = reg.drag_release_events(15.0, 57.5);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop");
        assert_eq!(drop.widget_id, INNER, "应路由到内层落点 id");
        assert_eq!(drop.item_index, Some(1));
        assert_eq!(drop.source_index, Some(1));
        // 不接管：两侧数据都保持原样，也不入模型回写队
        assert!(reg.take_dnd_reorder().is_none());
        assert_eq!(inner_rows(&reg, 20.0), vec!["A", "B", "C", "D"]);
    }

    /// 嵌套容器（ScrollView 里再套 ScrollView）：偏移沿祖先链**累加**，孙件屏幕矩形
    /// = 孙件位置 − 内层偏移 − 外层偏移，起拖坐标按累加量折算。
    #[test]
    fn nested_container_offsets_accumulate() {
        const INNER_SV: u64 = 3;
        // 外层内容模板 = 内层 ScrollView(id=3)，内层内容 = List(id=INNER)
        let mut inner_sv = Cmp::new("ScrollView".to_string());
        inner_sv.id = INNER_SV;
        let mut list = Cmp::new("List".to_string());
        list.id = INNER;
        inner_sv.children.push(list);
        let mut scroll = ScrollView::new(10.0, 20.0, 200.0, 300.0);
        scroll.set_content_template(Some(inner_sv));

        let mut reg = WidgetRegistry::new();
        reg.insert(SV, Arc::new(Mutex::new(Box::new(scroll) as Box<dyn Widget>)));
        let ptr = reg
            .get_any(INNER)
            .expect("嵌套两层仍应按 id 寻址到孙件")
            .0;
        {
            let mut w = ptr.lock().unwrap();
            let inner = w.as_any_mut().downcast_mut::<List>().expect("孙件应为 List");
            inner.set_data(vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()]);
            inner.item_height = 25.0;
        }
        // 外层滚 100、内层滚 30 → 累加 130
        for (host_id, offset) in [(SV, 100.0), (INNER_SV, 30.0)] {
            let w = reg
                .get_any(host_id)
                .unwrap_or_else(|| panic!("容器 {host_id} 应可寻址"))
                .0;
            let mut g = w.lock().unwrap();
            let scroll = g
                .as_any_mut()
                .downcast_mut::<ScrollView>()
                .expect("容器应为 ScrollView");
            scroll.scroll_offset = offset;
        }
        assert_eq!(reg.get_any(INNER).unwrap().1, (0.0, 130.0), "祖先链偏移应累加");

        reg.set_drag_caps(INNER, true, false);
        // 行 1 中心内容坐标 57.5 → 屏幕 57.5 - 130 = -72.5
        reg.drag_begin_at(15.0, -72.5);
        assert_eq!(reg.drag_source(), Some(INNER));
        let evs = reg.drag_move_events(15.0, -66.0);
        let start = evs
            .iter()
            .find(|e| e.event_type == EventType::DragStart)
            .expect("dragstart");
        assert_eq!(start.item_index, Some(1));
    }
}

/// M15·B2 框架自动接管同源行重排单测：List/Table/Tree 只声明 `draggable` 即得拖动换序，
/// 重排结果另存供 app 层回写 View 模型；无效放置（拖回自己槽位）与排序/过滤态不接管。
#[cfg(test)]
mod dnd_takeover_tests {
    use super::*;
    use crate::component::widget::list::List;
    use crate::component::widget::table::Table;
    use crate::component::widget::tree::{AnyTreeItemData, Tree, TreeItemData};

    /// 装入注册表并只登记**可拖拽源**位：同源默认落点位应由 `dnd_self_target_default` 自动补上。
    fn register(reg: &mut WidgetRegistry, id: u64, widget: Box<dyn Widget>) -> WidgetPtr {
        let ptr: WidgetPtr = Arc::new(Mutex::new(widget));
        reg.insert(id, ptr.clone());
        reg.set_drag_caps(id, true, false);
        ptr
    }

    /// 逐行读回行文本（走公开的行级协议 `hit_drag_item`，不依赖组件内部字段可见性）。
    fn row_texts(w: &dyn Widget, top: f32, row_h: f32, count: usize) -> Vec<String> {
        (0..count)
            .map(|i| {
                w.hit_drag_item(50.0, top + (i as f32 + 0.5) * row_h)
                    .map(|(_, text, _)| text)
                    .unwrap_or_default()
            })
            .collect()
    }

    fn list4() -> List {
        let mut list = List::new(0.0, 0.0, 100.0, 100.0);
        list.set_data(vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()]);
        list.item_height = 25.0;
        list
    }

    /// 端到端：行 1（B）拖到行 3 上释放 → 组件内换序、Drop 仍派发、重排结果入队供回写模型。
    #[test]
    fn list_drag_reorders_and_queues_model_writeback() {
        let mut reg = WidgetRegistry::new();
        let ptr = register(&mut reg, 10, Box::new(list4()));

        // 行 1 中心 y=37 起拖；行 3 区域 y=87 释放（插入位 3 → 移除后新索引 2）
        reg.drag_begin_at(50.0, 37.0);
        assert_eq!(reg.drag_source(), Some(10));
        let _ = reg.drag_move_events(50.0, 87.0);
        let evs = reg.drag_release_events(50.0, 87.0);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop 仍应派发");
        assert_eq!(drop.widget_id, 10);
        assert_eq!(drop.item_index, Some(3));
        assert_eq!(drop.source_index, Some(1));

        assert_eq!(row_texts(&**ptr.lock().unwrap(), 0.0, 25.0, 4), vec!["A", "C", "B", "D"]);
        assert_eq!(reg.take_dnd_reorder(), Some((10, 1, 2)));
        assert_eq!(reg.take_dnd_reorder(), None, "回写需求取走即清，不得残留到下次拖拽");
    }

    /// 拖回自己槽位（插入位紧邻自身）不算重排：数据不动、不入队，Drop 事件照旧派发供应用侧处理。
    #[test]
    fn list_drag_back_to_own_slot_is_noop() {
        let mut reg = WidgetRegistry::new();
        let ptr = register(&mut reg, 11, Box::new(list4()));

        reg.drag_begin_at(50.0, 37.0);
        let _ = reg.drag_move_events(50.0, 62.0);
        let evs = reg.drag_release_events(50.0, 62.0);
        assert!(evs.iter().any(|e| e.event_type == EventType::Drop));

        assert_eq!(row_texts(&**ptr.lock().unwrap(), 0.0, 25.0, 4), vec!["A", "B", "C", "D"]);
        assert!(reg.take_dnd_reorder().is_none());
    }

    /// 零 DSL 能力位回归：`set_drag_caps(id, true, false)` 里的 `false` 只代表「DSL 未写 `drop-target`」，
    /// 同源重排类组件的自身落点位不得被回收——该位曾被 `set_drop_target(id, false)` 抹掉，
    /// 使「只写 `draggable: true`」的 List 既无拖拽预览也得不到落点（整个 B1/B2 零 DSL 能力失效）。
    #[test]
    fn undeclared_drop_target_keeps_self_target_bit() {
        let mut reg = WidgetRegistry::new();
        register(&mut reg, 13, Box::new(list4()));

        reg.drag_begin_at(50.0, 12.0);
        // 首次越阈只发 DragStart，继续移动才发 DragOver（协调器阶段语义）。
        let _ = reg.drag_move_events(50.0, 20.0);
        let evs = reg.drag_move_events(50.0, 62.0);
        let over = evs
            .iter()
            .find(|e| e.event_type == EventType::DragOver)
            .expect("自身落点应命中 DragOver");
        assert_eq!(over.widget_id, 13);
        assert_eq!(over.item_index, Some(2), "DragOver 携插入行索引");
    }

    /// M15·B3 OS 文件拖放的注册表派发链（无头可验部分）：命中声明的放置落点即发 `@drop`，
    /// 携换行拼接的路径文本与 `Vec<String>` 快照（供回调 downcast）；光标处无落点则不发事件。
    #[test]
    fn os_file_drop_routes_to_declared_target() {
        let mut reg = WidgetRegistry::new();
        let ptr: WidgetPtr = Arc::new(Mutex::new(Box::new(list4())));
        reg.insert(14, ptr.clone());
        reg.set_drop_target(14, true);

        let evs = reg.handle_file_drop(50.0, 37.0, vec!["a.txt".to_string(), "b.txt".to_string()]);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("命中落点应发 @drop");
        assert_eq!(drop.widget_id, 14);
        assert_eq!(drop.item_data.as_deref(), Some("a.txt\nb.txt"));
        let files = drop
            .item_data_any
            .as_ref()
            .and_then(|a| a.downcast_ref::<Vec<String>>())
            .expect("路径列表应以 Vec<String> 快照携带");
        assert_eq!(files, &vec!["a.txt".to_string(), "b.txt".to_string()]);

        // 坐标未命中任何声明的落点：外部拖放无应用内源，不发 DragEnd 也不发 Drop
        assert!(reg.handle_file_drop(500.0, 500.0, vec!["c.txt".to_string()]).is_empty());
    }

    /// 选中项随被拖行位移，高亮不跟丢。
    #[test]
    fn list_reorder_moves_selection() {
        let mut list = list4();
        list.set_selected_index(1);
        let mut w: Box<dyn Widget> = Box::new(list);
        // 行 1 拖到末尾（插入位 4 → 新索引 3）：y=100 压在 List 下缘，`drop_index_at` 取到 item_count
        assert_eq!(w.dnd_auto_drop(Some(1), 50.0, 100.0), DndAuto::Reordered { from: 1, to: 3 });
        let list = w.as_any().downcast_ref::<List>().unwrap();
        assert_eq!(list.get_selected_index(), Some(3));
        assert_eq!(list.get_item_display_value(3).as_deref(), Some("B"));
    }

    /// Table：行重排接管；排序激活时行序由排序列决定，不接管（交应用侧 `@drop`）。
    #[test]
    fn table_row_reorder_takes_over_and_respects_selection() {
        let mut table = Table::new(0.0, 0.0, 200.0, 120.0);
        table.header_height = 20.0;
        table.row_height = 25.0;
        table.set_data(vec!["A".to_string(), "B".to_string(), "C".to_string()]);
        table.selected_row = Some(1);
        let mut w: Box<dyn Widget> = Box::new(table);

        // 行 1（B）拖到表尾（插入位 3 → 新索引 2）
        assert_eq!(w.dnd_auto_drop(Some(1), 50.0, 100.0), DndAuto::Reordered { from: 1, to: 2 });
        let texts = row_texts(&*w, 20.0, 25.0, 3);
        assert_eq!(texts, vec!["A", "C", "B"]);
        let table = w.as_any().downcast_ref::<Table>().unwrap();
        assert_eq!(table.selected_row, Some(2), "选中行应跟到新的行位置");
    }

    /// Tree：只接管根层重排（模型 `Vec<T>` 与根列表一一对应），嵌套层放下不接管。
    #[test]
    fn tree_root_reorder_takes_over_and_nested_declines() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 120.0);
        tree.set_row_height(25.0);
        tree.set_data(vec!["A".to_string(), "B".to_string(), "C".to_string()]);
        tree.restore_selected_path(&Some(vec![0]));
        let mut w: Box<dyn Widget> = Box::new(tree);

        // 根 0（行 0）拖到根 2 上（插入行 2 → 根层插入位 2 → 新索引 1）
        assert_eq!(w.dnd_auto_drop(Some(0), 50.0, 62.0), DndAuto::Reordered { from: 0, to: 1 });
        assert_eq!(row_texts(&*w, 0.0, 25.0, 3), vec!["B", "A", "C"]);
        let tree = w.as_any_mut().downcast_mut::<Tree>().unwrap();
        assert_eq!(tree.get_selected_path(), Some(&[1usize][..]), "选中路径首级索引随重排位移");
    }

    /// M15·T3 Tree 嵌套行（非根层）现由框架就地搬运：拖 A1 到 B 中部（Into）→ 子树移入 B 下。
    /// 子树不是绑定行模型，故为 Restructured（仅重绘、不入模型回写队）。
    #[test]
    fn tree_nested_row_moves_into_target() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 120.0);
        tree.set_row_height(25.0);
        let child: Box<dyn TreeItemData> = Box::new("A1".to_string());
        let root_a = AnyTreeItemData::new_with_children(Box::new("A".to_string()), vec![child]);
        let roots: Vec<Box<dyn TreeItemData>> =
            vec![Box::new(root_a) as Box<dyn TreeItemData>, Box::new("B".to_string())];
        tree.set_data_from_items(roots);
        tree.expand_all();
        let mut w: Box<dyn Widget> = Box::new(tree);

        // 可见行：A=0、A1=1、B=2；源为行 1（路径 [0,0]）拖到行 2（B）中部 → Into。
        assert_eq!(w.dnd_auto_drop(Some(1), 50.0, 62.0), DndAuto::Restructured);
        // 搬运后 B 展开含 A1：可见行序 A / B / A1。
        assert_eq!(row_texts(&*w, 0.0, 25.0, 3), vec!["A", "B", "A1"]);
    }

    /// 移动映射本身：上下两向的中间区间整体位移，区间外不变。
    #[test]
    fn dnd_mapped_index_covers_both_directions() {
        // 下行：旧 1 → 新 3，中间 2、3 前移一格
        assert_eq!(dnd_mapped_index(1, 1, 3), 3);
        assert_eq!(dnd_mapped_index(2, 1, 3), 1);
        assert_eq!(dnd_mapped_index(3, 1, 3), 2);
        assert_eq!(dnd_mapped_index(0, 1, 3), 0);
        // 上行：旧 3 → 新 1，中间 1、2 后移一格
        assert_eq!(dnd_mapped_index(3, 3, 1), 1);
        assert_eq!(dnd_mapped_index(1, 3, 1), 2);
        assert_eq!(dnd_mapped_index(2, 3, 1), 3);
        assert_eq!(dnd_mapped_index(4, 3, 1), 4);
    }
}

/// Switch 外部标签切换防残影的行为验证：
/// 外部标签（active-text/inactive-text、active-image/inactive-image）绘于胶囊 bounds 之外、
/// 随开/关换侧，增量重绘只刷新 Switch 自身区域无法清除另一侧旧标签像素。故带标签的开关在
/// 点击切换时须置 `needs_full_render`，走整帧 clear + 父背景重绘消除残影；无标签开关仍走
/// 增量渲染（track+knob 不透明自覆盖，无残影），不应触发全量重绘。
#[cfg(all(test, feature = "tiny-skia"))]
mod switch_toggle_render_tests {
    use super::*;
    use crate::component::widget::switch::Switch;

    fn click_center(reg: &mut WidgetRegistry, id: u64) {
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(300, 200);
        reg.handle_mouse_click(30.0, 16.0, &mut render);
        let _ = id;
    }

    #[test]
    fn labeled_switch_toggle_requests_full_render() {
        let mut reg = WidgetRegistry::new();
        let mut sw = Switch::new(0.0, 0.0, 96.0, 32.0);
        sw.set_active_text("开");
        sw.set_inactive_text("关");
        reg.insert(1, Arc::new(Mutex::new(Box::new(sw) as Box<dyn Widget>)));
        assert!(!reg.needs_full_render, "初始不应为全量渲染");

        click_center(&mut reg, 1);

        let w = reg.get(1).expect("Switch 应在注册表");
        assert!(
            w.lock().unwrap().as_any().downcast_ref::<Switch>().unwrap().checked,
            "点击应切换 checked"
        );
        assert!(reg.needs_full_render, "带外部标签的开关切换须强制全量渲染以清除旧标签残影");
    }

    #[test]
    fn plain_switch_toggle_stays_incremental() {
        let mut reg = WidgetRegistry::new();
        let sw = Switch::new(0.0, 0.0, 60.0, 32.0);
        reg.insert(2, Arc::new(Mutex::new(Box::new(sw) as Box<dyn Widget>)));

        click_center(&mut reg, 2);

        let w = reg.get(2).expect("Switch 应在注册表");
        assert!(
            w.lock().unwrap().as_any().downcast_ref::<Switch>().unwrap().checked,
            "点击应切换 checked"
        );
        assert!(!reg.needs_full_render, "无标签开关走增量渲染，不应触发全量重绘");
    }
}

/// M33·K1 焦点链收集与推进的**纯函数**单测（无头，覆盖判据「键盘可达性」的遍历骨架）。
/// 链顺序、tab-index 覆盖、不可聚焦/各状态过滤、`is_built` 过滤、hidden 子树截断，
/// 以及 `advance_focus` 前进/后退/环绕/脱链回退、文本件放行 Tab 的谓词。
#[cfg(test)]
mod focus_chain_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
    use std::collections::HashSet;

    /// 建一个带固定 id 的组件（id 直接给定，绕开原子计数器，便于断言链顺序）。
    fn comp(tag: &str, id: u64) -> Component {
        let mut c = Component::new(tag.to_string());
        c.id = id;
        c
    }

    /// 给组件加布尔属性。
    fn battr(c: &mut Component, k: &str, v: bool) {
        c.attributes.insert(k.to_string(), AttrValue::Bool(v));
    }

    /// 给组件加 `tab-index`（数字属性）。
    fn tabindex(c: &mut Component, n: f32) {
        c.attributes.insert("tab-index".to_string(), AttrValue::Number(n, None));
    }

    /// 全部 id 都视为「已建件」。
    fn all_built() -> impl Fn(u64) -> bool {
        |_| true
    }

    #[test]
    fn mixed_container_collects_focusable_in_tree_order() {
        // 混合容器：4 可聚焦(Button/Input/CheckBox/Select) + 若干非白件(Label/Divider/Image/VLayout)，含嵌套。
        let mut root = comp("VLayout", 1);
        root.children.push(comp("Label", 2));
        root.children.push(comp("Button", 3));
        let mut grp = comp("VLayout", 4);
        grp.children.push(comp("Input", 5));
        grp.children.push(comp("Divider", 6));
        grp.children.push(comp("CheckBox", 7));
        root.children.push(grp);
        root.children.push(comp("Image", 8));
        root.children.push(comp("Select", 9));

        let chain = collect_focus_chain(std::slice::from_ref(&root), &all_built());
        // 前序遍历命中可聚焦件（root VLayout/Label/Divider/Image 均非白名单）：
        // 3(Button) → 5(Input) → 7(CheckBox) → 9(Select)
        assert_eq!(chain, vec![3, 5, 7, 9]);
    }

    #[test]
    fn tab_index_positive_groups_sort_first_ascending() {
        let a = comp("Button", 10);
        let b = comp("Button", 11);
        let mut c = comp("Button", 12);
        tabindex(&mut c, 2.0);
        let mut d = comp("Button", 13);
        tabindex(&mut d, 1.0);
        let comps = vec![a, b, c, d];
        let chain = collect_focus_chain(&comps, &all_built());
        // tab-index>0 组优先升序：13(1) → 12(2)；其余按树序：10 → 11
        assert_eq!(chain, vec![13, 12, 10, 11]);
    }

    #[test]
    fn non_whitelist_and_optout_and_states_are_excluded() {
        let mut hidden = comp("Button", 20);
        battr(&mut hidden, "hidden", true);
        let mut notvis = comp("Button", 21);
        battr(&mut notvis, "visible", false);
        let mut disabled = comp("Button", 22);
        battr(&mut disabled, "disabled", true);
        let mut unenabled = comp("Button", 23);
        battr(&mut unenabled, "enabled", false);
        let mut optout = comp("Button", 24);
        battr(&mut optout, "focusable", false);
        let good = comp("Button", 25);
        let label = comp("Label", 26); // 非白名单
        let comps = vec![hidden, notvis, disabled, unenabled, optout, good, label];
        let chain = collect_focus_chain(&comps, &all_built());
        assert_eq!(chain, vec![25]);
    }

    #[test]
    fn unbuilt_ids_are_skipped() {
        let a = comp("Button", 30);
        let b = comp("Button", 31);
        let built: HashSet<u64> = [30].into_iter().collect();
        let chain = collect_focus_chain(&[a, b], &|id| built.contains(&id));
        assert_eq!(chain, vec![30]);
    }

    #[test]
    fn hidden_prunes_whole_subtree() {
        let mut parent = comp("Button", 40);
        battr(&mut parent, "hidden", true);
        // 子件即使可聚焦、未 hidden，也随父整棵子树被截断（hidden 命中即 continue，不再下钻）。
        parent.children.push(comp("Input", 41));
        let sibling = comp("Select", 42);
        let comps = vec![parent, sibling];
        let chain = collect_focus_chain(&comps, &all_built());
        // 40 hidden → 连 41 一起不入链；42 正常
        assert_eq!(chain, vec![42]);
    }

    #[test]
    fn advance_focus_forward_backward_wrap_and_off_chain() {
        let chain = [100u64, 200, 300];
        // 前进
        assert_eq!(WidgetRegistry::advance_focus(&chain, None, true), Some(100));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(100), true), Some(200));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(300), true), Some(100));
        // 后退
        assert_eq!(WidgetRegistry::advance_focus(&chain, None, false), Some(300));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(100), false), Some(300));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(300), false), Some(200));
        // 当前 id 不在链上（已销毁/被过滤）⇒ forward 取链首、backward 取链尾
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(999), true), Some(100));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(999), false), Some(300));
        // 空链
        assert_eq!(WidgetRegistry::advance_focus(&[], Some(1), true), None);
    }

    #[test]
    fn text_editor_predicate_gates_tab_release() {
        let mut reg = WidgetRegistry::new();
        let comps = vec![comp("Code", 50), comp("Button", 51), comp("TextArea", 52), comp("Input", 53)];
        reg.set_focus_source(&comps);

        reg.focused_id = Some(50); // Code → 合法吃 Tab 缩进
        assert!(reg.focused_is_text_editor(), "Code 聚焦应放行 Tab");
        reg.focused_id = Some(52); // TextArea → 放行
        assert!(reg.focused_is_text_editor(), "TextArea 聚焦应放行 Tab");
        reg.focused_id = Some(53); // Input 单行→ 不缩进、不放行
        assert!(!reg.focused_is_text_editor(), "Input 不应放行 Tab");
        reg.focused_id = Some(51); // Button
        assert!(!reg.focused_is_text_editor());
        reg.focused_id = None;
        assert!(!reg.focused_is_text_editor());
    }

    #[test]
    fn tab_navigation_advances_and_wraps_over_built_widgets() {
        let mut reg = WidgetRegistry::new();
        // 两个 Button 实建件（is_built 才能通过），id 与 focus_source 对齐。
        let b0 = Button::new(0.0, 0.0, 80.0, 30.0, "A");
        let b1 = Button::new(0.0, 40.0, 80.0, 30.0, "B");
        reg.insert(100, Arc::new(Mutex::new(Box::new(b0) as Box<dyn Widget>)));
        reg.insert(101, Arc::new(Mutex::new(Box::new(b1) as Box<dyn Widget>)));
        reg.set_focus_source(&[comp("Button", 100), comp("Button", 101)]);
        let mods = crate::event::KeyMods::default();

        // 首个 Tab：无焦点 → 取链首 100（Button 间移动无 blur/change）。
        let evs = reg.handle_key_event("Tab", mods);
        assert_eq!(reg.focused_widget_id(), Some(100), "首次 Tab 应聚焦链首");
        assert!(evs.is_empty(), "Button 间移动不应产生 blur/change");

        reg.handle_key_event("Tab", mods);
        assert_eq!(reg.focused_widget_id(), Some(101));

        // 环绕：101 → 100
        reg.handle_key_event("Tab", mods);
        assert_eq!(reg.focused_widget_id(), Some(100));

        // Shift+Tab 反向：100 → 环绕到 101
        let mut shift = crate::event::KeyMods::default();
        shift.shift = true;
        reg.handle_key_event("Tab", shift);
        assert_eq!(reg.focused_widget_id(), Some(101), "Shift+Tab 应反向");
    }
}

/// M33·K2 模态焦点域单测（无头）：`modal_stack` push/pop + opener 捕获/归还（含嵌套两层 LIFO）、
/// `sync_modal_frames` 按可见性 reconcile、`effective_focus_chain` 封闭、`focusable_inner_ids` 钩子。
#[cfg(test)]
mod focus_modal_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use crate::component::widget::dialog::Dialog;
    use huiyu_gui_ui::tree::tokenizer::Component;

    /// 建一个带固定 id 的组件。
    fn comp(tag: &str, id: u64) -> Component {
        let mut c = Component::new(tag.to_string());
        c.id = id;
        c
    }

    /// 把一个 Button 作为实建件插入注册表（供 opener 归还时 `contains_key` 判定存活）。
    fn add_button(reg: &mut WidgetRegistry, id: u64) {
        let b = Button::new(0.0, 0.0, 80.0, 30.0, "B");
        reg.insert(id, Arc::new(Mutex::new(Box::new(b) as Box<dyn Widget>)));
    }

    /// 把一个（可见）Dialog 作为模态宿主插入主注册表。
    fn add_visible_dialog(reg: &mut WidgetRegistry, id: u64) {
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.show();
        reg.insert(id, Arc::new(Mutex::new(Box::new(d) as Box<dyn Widget>)));
    }

    #[test]
    fn push_captures_opener_and_pop_restores_it() {
        let mut reg = WidgetRegistry::new();
        add_button(&mut reg, 7); // opener 件
        reg.focused_id = Some(7);

        reg.push_modal_frame_with_scope(900, vec![700, 701]);
        assert_eq!(reg.modal_stack.len(), 1);
        assert_eq!(reg.modal_stack[0].opener_focus, Some(7), "push 应捕获打开前焦点");
        assert_eq!(reg.modal_stack[0].scope_ids, vec![700, 701]);

        // 模拟 Tab 到浮层内件后再归还。
        reg.focused_id = Some(700);
        assert!(reg.pop_modal_and_restore(), "pop 应报告发生了归还");
        assert_eq!(reg.modal_stack.len(), 0);
        assert_eq!(reg.focused_id, Some(7), "关闭应归还 opener");
    }

    #[test]
    fn pop_without_alive_opener_clears_focus() {
        let mut reg = WidgetRegistry::new();
        reg.focused_id = Some(999); // 999 未建件
        reg.push_modal_frame_with_scope(900, vec![700]);
        assert_eq!(reg.modal_stack[0].opener_focus, Some(999));
        assert!(reg.pop_modal_and_restore());
        assert_eq!(reg.focused_id, None, "opener 件已销毁 ⇒ 焦点置 None");
    }

    #[test]
    fn nested_two_level_lifo_restore_order() {
        let mut reg = WidgetRegistry::new();
        add_button(&mut reg, 7); // 最外层 opener
        add_button(&mut reg, 700); // 外层内件（内层 opener）
        reg.focused_id = Some(7);
        reg.push_modal_frame_with_scope(900, vec![700, 701]); // 外层 Dialog
        reg.focused_id = Some(700); // Tab 进外层内件
        reg.push_modal_frame_with_scope(901, vec![800]); // 内层 Dialog，opener=700
        assert_eq!(reg.modal_stack.len(), 2);
        assert_eq!(reg.modal_stack[1].opener_focus, Some(700));

        // 关内层 ⇒ 归还到外层内件 700；关外层 ⇒ 归还到 7。LIFO。
        assert!(reg.pop_modal_and_restore());
        assert_eq!(reg.focused_id, Some(700), "内层关闭应归还到外层内件");
        assert!(reg.pop_modal_and_restore());
        assert_eq!(reg.focused_id, Some(7), "外层关闭应归还到 opener");
        assert!(reg.modal_stack.is_empty());
    }

    #[test]
    fn sync_modal_frames_opens_and_closes_by_visibility() {
        let mut reg = WidgetRegistry::new();
        add_button(&mut reg, 7);
        add_visible_dialog(&mut reg, 900);
        reg.focused_id = Some(7);

        // 首次协调：检测到可见 Dialog ⇒ 压帧、捕获 opener=7。
        reg.sync_modal_frames();
        assert_eq!(reg.modal_stack.len(), 1, "可见 Dialog 应压入一帧");
        assert_eq!(reg.modal_stack[0].source_id, 900);
        assert_eq!(reg.modal_stack[0].opener_focus, Some(7));

        // 幂等：重复协调不重复压栈。
        reg.sync_modal_frames();
        assert_eq!(reg.modal_stack.len(), 1, "已入栈者不应重复压入");

        // Dialog 隐藏 ⇒ 协调弹帧并归还 opener。
        {
            let w = reg.widgets.get(&900).cloned().unwrap();
            let mut g = w.lock().unwrap();
            if let Some(d) = g.as_any_mut().downcast_mut::<Dialog>() {
                d.hide();
            }
        }
        reg.focused_id = Some(123); // 模拟焦点已在浮层内件
        reg.sync_modal_frames();
        assert!(reg.modal_stack.is_empty(), "隐藏后协调应弹帧");
        assert_eq!(reg.focused_id, Some(7), "关闭协调应归还 opener");
    }

    #[test]
    fn effective_chain_closes_to_scope_and_falls_back_for_inner_only() {
        let mut reg = WidgetRegistry::new();
        add_button(&mut reg, 10);
        add_button(&mut reg, 11);
        reg.set_focus_source(&[comp("Button", 10), comp("Button", 11)]);

        // 栈顶作用域含主链中的 11 ⇒ 封闭为主链 ∩ scope = [11]。
        reg.push_modal_frame_with_scope(900, vec![11]);
        assert_eq!(reg.effective_focus_chain(), vec![11]);

        // 栈顶作用域全为浮层内部件（不在主注册表 ⇒ 主链过滤后为空）⇒ 退化用 scope 原序。
        reg.pop_modal_and_restore();
        reg.push_modal_frame_with_scope(901, vec![900, 901]);
        assert_eq!(reg.effective_focus_chain(), vec![900, 901]);

        // 空栈 ⇒ 取全链。
        reg.pop_modal_and_restore();
        assert_eq!(reg.effective_focus_chain(), vec![10, 11]);
    }

    #[test]
    fn dialog_focusable_inner_ids_returns_whitelist_children() {
        // Dialog 内容区 Input(501)+Label(502)+Button(503) ⇒ 钩子交出可聚焦件 [501,503]（Label 非白名单）。
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        let mut host = Component::new("Dialog".to_string());
        host.children.push(comp("Input", 501));
        host.children.push(comp("Label", 502));
        host.children.push(comp("Button", 503));
        d.build_content_children(&host, 0.0, 0.0, 400.0, 300.0);

        let boxed: Box<dyn Widget> = Box::new(d);
        let ids = boxed.focusable_inner_ids();
        assert_eq!(ids, vec![501, 503], "应只交出命中可聚焦白名单的内容子件");
    }
}

/// M33·K4 无障碍树遍历单测（无头）：结构/默认 role 映射/role 覆盖/name 回退优先级/
/// `accessible-hidden` 整节点连同子树剔除/disabled・hidden 仍进树仅带状态位。
#[cfg(test)]
mod a11y_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::Component;

    fn comp(tag: &str, id: u64) -> Component {
        let mut c = Component::new(tag.to_string());
        c.id = id;
        c
    }
    fn sattr(c: &mut Component, k: &str, v: &str) {
        c.attributes.insert(k.to_string(), AttrValue::String(v.to_string()));
    }
    fn battr(c: &mut Component, k: &str, v: bool) {
        c.attributes.insert(k.to_string(), AttrValue::Bool(v));
    }

    #[test]
    fn default_roles_and_tree_structure() {
        let mut root = comp("VLayout", 1);
        let mut btn = comp("Button", 2);
        sattr(&mut btn, "text", "保存");
        let mut inner = comp("VLayout", 3);
        inner.children.push(comp("Input", 4));
        inner.children.push(comp("Label", 5));
        root.children.push(btn);
        root.children.push(inner);

        let tree = build_a11y_nodes(&[root]);
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].role, "generic"); // VLayout
        assert_eq!(tree[0].children.len(), 2);
        let b = &tree[0].children[0];
        assert_eq!(b.role, "button");
        assert_eq!(b.name.as_deref(), Some("保存")); // 回退 text
        let inner_node = &tree[0].children[1];
        assert_eq!(inner_node.role, "generic");
        assert_eq!(inner_node.children[0].role, "textbox"); // Input
        assert_eq!(inner_node.children[1].role, "text"); // Label
    }

    #[test]
    fn role_override_and_name_priority() {
        let mut c = comp("VBox", 10);
        sattr(&mut c, "accessible-role", "region");
        sattr(&mut c, "accessible-name", "自定义名");
        sattr(&mut c, "text", "应被忽略");
        let tree = build_a11y_nodes(&[c]);
        assert_eq!(tree[0].role, "region");
        assert_eq!(tree[0].name.as_deref(), Some("自定义名"));
    }

    #[test]
    fn name_fallback_order_label_then_title() {
        // 无 text、有 label ⇒ label（label 优先于 title）。
        let mut c = comp("Custom", 11);
        sattr(&mut c, "label", "标签名");
        sattr(&mut c, "title", "标题名");
        let tree = build_a11y_nodes(&[c]);
        assert_eq!(tree[0].name.as_deref(), Some("标签名"));
        // 仅有 title ⇒ title。
        let mut d = comp("Custom", 12);
        sattr(&mut d, "title", "仅标题");
        let t2 = build_a11y_nodes(&[d]);
        assert_eq!(t2[0].name.as_deref(), Some("仅标题"));
        // 都无 ⇒ None。
        let e = comp("Custom", 13);
        assert_eq!(build_a11y_nodes(&[e])[0].name, None);
    }

    #[test]
    fn accessible_hidden_prunes_node_and_subtree() {
        let mut hidden = comp("VLayout", 20);
        battr(&mut hidden, "accessible-hidden", true);
        hidden.children.push(comp("Button", 21));
        let mut btnsib = comp("Button", 22);
        battr(&mut btnsib, "accessible-hidden", false); // 显式 false ⇒ 保留
        let tree = build_a11y_nodes(&[hidden, btnsib]);
        // 20 连同子树 21 被剔除；22 保留。
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].role, "button");
        assert!(!tree[0].hidden_from_a11y);
    }

    #[test]
    fn disabled_and_hidden_keep_state_bits_but_stay_in_tree() {
        let mut dis = comp("Button", 30);
        battr(&mut dis, "disabled", true);
        let mut hid = comp("Button", 31);
        battr(&mut hid, "hidden", true);
        let mut notvis = comp("Button", 32);
        battr(&mut notvis, "visible", false);
        let tree = build_a11y_nodes(&[dis, hid, notvis]);
        assert_eq!(tree.len(), 3, "disabled/hidden 件仍进树（仅带状态位）");
        assert!(!tree[0].enabled, "disabled ⇒ enabled=false");
        assert!(tree[0].visible);
        assert!(!tree[1].visible, "hidden ⇒ visible=false");
        assert!(tree[1].enabled);
        assert!(!tree[2].visible, "visible:false ⇒ visible=false");
    }

    #[test]
    fn default_a11y_role_table() {
        assert_eq!(default_a11y_role("Button"), "button");
        assert_eq!(default_a11y_role("Input"), "textbox");
        assert_eq!(default_a11y_role("TextArea"), "textbox");
        assert_eq!(default_a11y_role("Label"), "text");
        assert_eq!(default_a11y_role("CheckBox"), "checkbox");
        assert_eq!(default_a11y_role("List"), "list");
        assert_eq!(default_a11y_role("Table"), "table");
        assert_eq!(default_a11y_role("Tree"), "tree");
        assert_eq!(default_a11y_role("Divider"), "generic");
    }
}

/// M34·H1–H5 浮层宿主内容子件作用域（HostScope）无头门禁。
///
/// 钉住的是「抽屉/对话框内容区支持所有组件」这一整组语义：子件在派发期间被临时主表化，
/// 于是那条 35+ 组件的通用分发链原样就能服务它们——可点（Button）、可展开可落值（Select 的
/// 下拉真的进 Overlay 层并能注销）、可滚（List，且不外泄到背后被遮住的基础层滚动件）、可打字
/// （Input 经焦点指针定位宿主）；关闭宿主不留孤儿浮层；派发结束主表逐字复原。
#[cfg(test)]
mod host_scope_content_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use crate::component::widget::dialog::{Dialog, DialogChild};
    use crate::component::widget::drawer::Drawer;
    use crate::component::widget::input::Input;
    use crate::component::widget::list::List;
    use crate::component::widget::select::Select;
    use crate::event::EventType;

    const WIN_W: f32 = 800.0;
    const WIN_H: f32 = 600.0;
    const PANEL_W: f32 = 300.0;

    /// 建指针（与工厂产物同型：`Arc<Mutex<Box<dyn Widget>>>`）
    fn ptr<W: Widget + 'static>(w: W) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(w) as Box<dyn Widget>))
    }

    /// 现读子件状态：子件指针与临时主表里是同一份 `Arc`，故作用域内的改动在这里可直接回读
    fn read<T: 'static, R>(p: &WidgetPtr, f: impl FnOnce(&T) -> R) -> R {
        let g = p.lock().unwrap();
        f(g.as_any().downcast_ref::<T>().expect("内容子件类型不符"))
    }

    /// 手工挂一个 Drawer 内容子件（口径同 `create_and_push`：`base_*` 记相对面板原点的偏移，
    /// 子件自身 x/y 由 `position_children` 还原成窗口绝对坐标——这正是 HostScope 的前提）
    fn push_child(d: &mut Drawer, widget: WidgetPtr, id: u64, tag: &str, x: f32, y: f32, w: f32, h: f32) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: x - d.x,
            base_y: y - d.y,
            w,
            h,
            tag: tag.to_string(),
            click_handler: None,
        });
    }

    /// 同 `push_child`，Dialog 侧
    fn push_dialog_child(d: &mut Dialog, widget: WidgetPtr, id: u64, tag: &str, x: f32, y: f32, w: f32, h: f32) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: x - d.x,
            base_y: y - d.y,
            w,
            h,
            tag: tag.to_string(),
            click_handler: None,
        });
    }

    /// 装配一个左贴边、全高的可见抽屉并按 registry 口径注册其 Overlay（bounds 取全窗 ⇒ 模态）
    fn mount_drawer(reg: &mut WidgetRegistry, id: u64, d: Drawer) {
        reg.window_width = WIN_W;
        reg.window_height = WIN_H;
        reg.insert(id, ptr(d));
        reg.show_drawer(id);
    }

    /// 同 `mount_drawer`，Dialog 侧
    fn mount_dialog(reg: &mut WidgetRegistry, id: u64, d: Dialog) {
        reg.window_width = WIN_W;
        reg.window_height = WIN_H;
        reg.insert(id, ptr(d));
        reg.show_dialog(id);
    }

    fn has_entry(reg: &WidgetRegistry, source_id: u64) -> bool {
        reg.overlay_entries.iter().any(|e| e.source_id == source_id)
    }

    /// 可见但**未注册 Overlay** 的抽屉（模拟 `visible: {{字段}}` 绑定直接置可见的旁路）
    fn visible_base_list(reg: &mut WidgetRegistry, id: u64) -> WidgetPtr {
        let l = list_at(10.0, 280.0, 280.0, 140.0);
        let p = ptr(l);
        reg.insert(id, p.clone());
        p
    }

    /// 可即时落位的 List：关掉渐进与惯性，本用例断言的是「谁被滚走」，不是动画曲线
    fn list_at(x: f32, y: f32, w: f32, h: f32) -> List {
        let mut l = List::new(x, y, w, h);
        l.smooth_enabled = false;
        l.inertia_enabled = false;
        // item_height 默认 50 ⇒ 内容 1000px > 视口，可滚范围 900（足够吃掉一格 -30）
        l.set_item_count(20);
        l
    }

    fn input_at(x: f32, y: f32, w: f32, h: f32) -> Input {
        let mut i = Input::new();
        i.x = x;
        i.y = y;
        i.width = w;
        i.height = h;
        i
    }

    fn select_child() -> WidgetPtr {
        let mut s = Select::new(20.0, 160.0, 200.0, 36.0);
        s.add_option("苹果", "apple");
        s.add_option("香蕉", "banana");
        ptr(s)
    }

    /// 事件摘要（断言失败时给出可比对的清单，而不是整棵 Debug 树）
    fn brief(events: &[Event]) -> Vec<(EventType, u64)> {
        events.iter().map(|e| (e.event_type.clone(), e.widget_id)).collect()
    }

    /// H4 按下门面：抽屉里的 Button（旧白名单之外的组件同样受益）由通用链以**子件 id** 派发
    /// `@click`，背后基础层件不被带动，且派发结束主表复原。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn drawer_child_button_click_goes_through_generic_chain() {
        let mut reg = WidgetRegistry::new();
        let base = ptr(Button::new(500.0, 100.0, 120.0, 40.0, "背后"));
        reg.insert(10, base.clone());

        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        let btn = ptr(Button::new(20.0, 120.0, 120.0, 40.0, "保存"));
        push_child(&mut d, btn.clone(), 21, "Button", 20.0, 120.0, 120.0, 40.0);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(80.0, 140.0, &mut render);

        assert!(
            events.iter().any(|e| e.event_type == EventType::Click && e.widget_id == 21),
            "抽屉里的 Button 应由通用链以子件 id 派发 @click，实得: {:?}",
            brief(&events)
        );
        assert!(read::<Button, _>(&btn, |b| b.is_pressed), "按下态须落到抽屉里的按钮");
        assert!(!read::<Button, _>(&base, |b| b.is_pressed), "背后的基础层按钮不得被带动");
        assert!(reg.host_scope.is_none(), "派发结束必须退出作用域");
        assert_eq!(reg.widgets.len(), 2, "换表必须成对：主表回到抽屉与背后按钮这两件");
        assert!(!reg.widgets.contains_key(&21), "子件不得残留在真实主表里");
    }

    /// H5 子件的下拉浮层：展开时经通用链注册进 Overlay 层，作用域结束后迁入内层源映射；
    /// 点选项走 Overlay 命中链落值 + 收起 + 注销，并以子件 id 派发 `@change`。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn drawer_child_select_opens_panel_commits_and_releases() {
        let mut reg = WidgetRegistry::new();
        let sel = select_child();
        let (sx, sy, sw, sh) = read::<Select, _>(&sel, |s| (s.x, s.y, s.width, s.height));
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        push_child(&mut d, sel.clone(), 22, "Select", sx, sy, sw, sh);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(sx + 40.0, sy + 12.0, &mut render);
        assert!(read::<Select, _>(&sel, |s| s.is_expanded), "抽屉里的 Select 应能展开");
        assert!(has_entry(&reg, 22), "展开的下拉应注册进 Overlay 层");
        assert!(reg.overlay_inner_sources.contains_key(&22), "作用域结束后子件下拉须迁入内层源映射");
        assert!(
            !events.iter().any(|e| e.event_type == EventType::Close && e.widget_id == 20),
            "点内容子件不得关闭抽屉，实得: {:?}",
            brief(&events)
        );

        // 选项行在子件矩形之外 ⇒ 本轮不入作用域，由 Overlay 命中链接手（与 ScrollView 内部件同构）
        let (list_y, item_h) = read::<Select, _>(&sel, |s| (s.y + s.wrap_content_height(), s.dropdown_item_height()));
        let events = reg.handle_mouse_click(sx + 40.0, list_y + item_h + 2.0, &mut render);
        assert_eq!(
            read::<Select, _>(&sel, |s| s.get_selected_value().unwrap_or("").to_string()),
            "banana",
            "第二个选项应真的落值"
        );
        assert!(!read::<Select, _>(&sel, |s| s.is_expanded), "单选命中后下拉应收起");
        assert!(!has_entry(&reg, 22), "收起后须注销下拉 Overlay");
        assert!(!reg.overlay_inner_sources.contains_key(&22), "收起后须清掉内层源映射");
        assert!(
            events.iter().any(|e| e.event_type == EventType::Change
                && e.widget_id == 22
                && e.text() == "banana"),
            "@change 应以子件 id 携带新值，实得: {:?}",
            brief(&events)
        );
        let drawer_ptr = reg.get(20).unwrap();
        assert!(read::<Drawer, _>(&drawer_ptr, |dr| dr.is_visible), "选完一项不该顺手关掉抽屉");
    }

    /// H2 滚轮门面：光标落在抽屉面板内时只滚子件，绝不带走被遮在背后的基础层列表；
    /// 子件的脏态折算成宿主 Overlay 重绘（子件 id 不在真实主表，脏集合里留着也画不出来）。
    #[test]
    fn wheel_inside_drawer_scrolls_only_child_list() {
        let mut reg = WidgetRegistry::new();
        let base_list = visible_base_list(&mut reg, 10);

        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        let child_list = ptr(list_at(20.0, 300.0, 260.0, 100.0));
        push_child(&mut d, child_list.clone(), 23, "List", 20.0, 300.0, 260.0, 100.0);
        mount_drawer(&mut reg, 20, d);

        // 同一个点同时落在基础层列表与抽屉内列表之上——旧行为是两者一起滚（等于抽屉背后被偷滚）
        let _ = reg.handle_mouse_wheel(60.0, 340.0, 0.0, -30.0);

        assert_eq!(read::<List, _>(&child_list, |l| l.scroll_offset), 30.0, "抽屉里的列表应被滚走");
        assert_eq!(read::<List, _>(&base_list, |l| l.scroll_offset), 0.0, "被遮在背后的基础层列表不得被带动");
        assert!(reg.overlay_dirty, "子件脏态须折算为宿主 Overlay 重绘");
        assert!(!reg.dirty_widgets.contains(&23), "子件 id 不该残留在真实主表的脏集合里");
    }

    /// H4 打字门面：焦点指针回填到抽屉里的 Input 后，字符经 `focused_host_id` 进作用域，
    /// 以子件 id 派发 `@input`，背后的输入框吃不到这次打字。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn typing_goes_into_drawer_child_input() {
        let mut reg = WidgetRegistry::new();
        let base_input = ptr(input_at(500.0, 100.0, 160.0, 32.0));
        reg.insert(11, base_input.clone());

        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        let input = ptr(input_at(20.0, 200.0, 160.0, 32.0));
        push_child(&mut d, input.clone(), 24, "Input", 20.0, 200.0, 160.0, 32.0);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        reg.handle_mouse_click(80.0, 220.0, &mut render);
        assert!(read::<Input, _>(&input, |i| i.is_focused), "点抽屉里的输入框应真的聚焦");
        assert_eq!(reg.focused_id, Some(24), "作用域结束后焦点指针须回填到子件（否则后续打字无从定位宿主）");

        let events = reg.handle_char_input('a');
        assert_eq!(read::<Input, _>(&input, |i| i.text.clone()), "a", "字符应落进抽屉里的输入框");
        assert!(
            events.iter().any(|e| e.event_type == EventType::Input
                && e.widget_id == 24
                && e.text() == "a"),
            "应派发 @input（携实时文本），实得: {:?}",
            brief(&events)
        );
        assert_eq!(read::<Input, _>(&base_input, |i| i.text.clone()), "", "背后输入框不得吃到这次打字");
    }

    /// H3 关闭入口清理：`hide_drawer` 注销宿主的同时必须收掉其子件留下的下拉与内层源映射。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn hide_drawer_purges_child_dropdown() {
        let mut reg = WidgetRegistry::new();
        let sel = select_child();
        let (sx, sy, sw, sh) = read::<Select, _>(&sel, |s| (s.x, s.y, s.width, s.height));
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        push_child(&mut d, sel.clone(), 22, "Select", sx, sy, sw, sh);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        reg.handle_mouse_click(sx + 40.0, sy + 12.0, &mut render);
        assert!(has_entry(&reg, 22), "前置装配：下拉应已展开");

        reg.hide_drawer(20);
        assert!(!has_entry(&reg, 20), "抽屉自身的 Overlay 应注销");
        assert!(!has_entry(&reg, 22), "关闭抽屉须连带注销其子件留下的下拉");
        assert!(!reg.overlay_inner_sources.contains_key(&22), "关闭抽屉须清掉内层源映射");
    }

    /// H3 孤儿浮层自愈：`visible: {{字段}}` 绑定直接置不可见时既不经 `show_drawer` 也不经
    /// `hide_drawer`，上一次展开的子件下拉就成了孤儿（挂在 Overlay 层永久吃点击）。
    /// 改在每次按下入口按可见性回收，不依赖任何单一关闭入口。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn binding_style_close_is_self_healed_on_next_press() {
        let mut reg = WidgetRegistry::new();
        let sel = select_child();
        let (sx, sy, sw, sh) = read::<Select, _>(&sel, |s| (s.x, s.y, s.width, s.height));
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        push_child(&mut d, sel.clone(), 22, "Select", sx, sy, sw, sh);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        reg.handle_mouse_click(sx + 40.0, sy + 12.0, &mut render);
        assert!(has_entry(&reg, 22), "前置装配：下拉应已展开");

        // 绕过 show/hide 入口：等价于绑定重放把 `is_visible` 直接写 false
        let host = reg.get(20).unwrap();
        host.lock().unwrap().as_any_mut().downcast_mut::<Drawer>().unwrap().hide();

        // 下一次按下（落在遮罩区）即回收孤儿浮层
        reg.handle_mouse_click(600.0, 400.0, &mut render);
        assert!(!has_entry(&reg, 22), "宿主已不可见时其子件的下拉须被自愈回收");
        assert!(!reg.overlay_inner_sources.contains_key(&22), "回收须一并清掉内层源映射");
    }

    /// Dialog 与 Drawer 共用同一套钩子与分发链（本次一并升级），抽屉侧的能力在对话框侧同样成立。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn dialog_child_button_click_goes_through_generic_chain() {
        let mut reg = WidgetRegistry::new();
        let base = ptr(Button::new(60.0, 60.0, 120.0, 40.0, "背后"));
        reg.insert(10, base.clone());

        let mut dlg = Dialog::new(200.0, 150.0, 400.0, 300.0, "提示");
        let btn = ptr(Button::new(240.0, 250.0, 120.0, 40.0, "确定"));
        push_dialog_child(&mut dlg, btn.clone(), 31, "Button", 240.0, 250.0, 120.0, 40.0);
        mount_dialog(&mut reg, 30, dlg);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(300.0, 270.0, &mut render);

        assert!(
            events.iter().any(|e| e.event_type == EventType::Click && e.widget_id == 31),
            "对话框里的 Button 应由通用链以子件 id 派发 @click，实得: {:?}",
            brief(&events)
        );
        assert!(read::<Button, _>(&btn, |b| b.is_pressed), "按下态须落到对话框里的按钮");
        assert!(!read::<Button, _>(&base, |b| b.is_pressed), "背后的基础层按钮不得被带动");
        assert!(reg.host_scope.is_none(), "派发结束必须退出作用域");
        assert!(!reg.widgets.contains_key(&31), "子件不得残留在真实主表里");
    }
}

/// M41·R1：运行期态自述钩子的**通用递归**（采集 / 深度回注 / bound_attrs 下发）回归。
///
/// 这里刻意不借任何真实容器，而是用一个自定义探针件：要守的恰恰是「新增容器只要覆写
/// `child_widget_entries` 就自动被覆盖」这条契约——旧的手写快照对各自维护一份容器白名单，
/// 换成真实容器来测等于把白名单又写了一遍，测不到契约本身。
#[cfg(test)]
mod runtime_state_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// 探针件：自报一个整数态，并留下采集时收到的 `bound_attrs` 条数（验证上下文真的传到件里）。
    struct StateProbe {
        value: usize,
        seen_bound_count: AtomicUsize,
        children: Vec<(u64, WidgetPtr)>,
    }

    impl StateProbe {
        fn new(value: usize) -> Self {
            Self { value, seen_bound_count: AtomicUsize::new(usize::MAX), children: Vec::new() }
        }
    }

    impl Widget for StateProbe {
        fn render(&self, _render: &mut dyn Render) {}
        fn set_position(&mut self, _x: f32, _y: f32) {}
        fn set_size(&mut self, _width: f32, _height: f32) {}
        fn get_position(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn get_size(&self) -> (f32, f32) {
            (10.0, 10.0)
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn child_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
            self.children.clone()
        }
        fn runtime_state_snapshot(&self, bound_attrs: &[String]) -> Option<RuntimeState> {
            self.seen_bound_count.store(bound_attrs.len(), Ordering::SeqCst);
            Some(Box::new(self.value) as RuntimeState)
        }
        fn restore_runtime_state(&mut self, state: RuntimeState) {
            if let Ok(v) = state.downcast::<usize>() {
                self.value = *v;
            }
        }
    }

    fn probe(value: usize) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(StateProbe::new(value)) as Box<dyn Widget>))
    }

    /// 子件**不进主注册表**（容器自持）时也必须被抓到、并且按各自的 `bound_attrs` 下发。
    /// 这是旧 `get_all_stacked_selections` 的头号缺陷：它只扫顶层 `widgets`。
    #[test]
    fn collect_recurses_into_host_owned_children_and_passes_bound_attrs() {
        let mut reg = WidgetRegistry::new();
        let child = probe(7);
        let mut parent = StateProbe::new(3);
        parent.children.push((21, child.clone()));
        reg.insert(20, Arc::new(Mutex::new(Box::new(parent) as Box<dyn Widget>)));

        let mut bound: HashMap<u64, Vec<String>> = HashMap::new();
        bound.insert(21, vec!["value".to_string()]);
        let states = reg.collect_runtime_states(&bound);

        assert_eq!(states.len(), 2, "容器自身与宿主自持子件都该被抓到（旧口径只余顶层一件）");
        let ids: Vec<u64> = states.iter().map(|(id, _)| *id).collect();
        assert!(ids.contains(&20) && ids.contains(&21), "应按 (id, 载荷) 交出，实得 {ids:?}");
        // 上下文按 id 各取各的：顶层无声明=0 条，子件声明了 1 条
        let seen_top = |id: u64| {
            let w = reg.get(id).unwrap();
            let g = w.lock().unwrap();
            g.as_any().downcast_ref::<StateProbe>().unwrap().seen_bound_count.load(Ordering::SeqCst)
        };
        assert_eq!(seen_top(20), 0, "顶层件未声明绑定 ⇒ 收到空清单");
        let seen_child = {
            let cw = child.lock().unwrap();
            cw.as_any().downcast_ref::<StateProbe>().unwrap().seen_bound_count.load(Ordering::SeqCst)
        };
        assert_eq!(seen_child, 1, "bound_attrs 须按子件 id 下发");
    }

    /// 回注必须能沿同一条递归放回宿主自持的子件，并标脏让增量路径也重绘。
    #[test]
    fn apply_reaches_nested_child_and_marks_dirty() {
        let mut reg = WidgetRegistry::new();
        let child = probe(7);
        let mut parent = StateProbe::new(3);
        parent.children.push((21, child.clone()));
        reg.insert(20, Arc::new(Mutex::new(Box::new(parent) as Box<dyn Widget>)));

        reg.apply_runtime_states(vec![(21, Box::new(99usize) as RuntimeState)]);

        assert_eq!(
            child.lock().unwrap().as_any().downcast_ref::<StateProbe>().unwrap().value,
            99,
            "嵌套件顶层 map 里没有，回注须沿 child_widget_entries 深度寻址"
        );
        assert!(reg.dirty_widgets.contains(&21), "回注后须标脏，否则增量渲染不重绘该件");
    }

    /// 两件容错：件在新树里不存在（被删/换 tag）与载荷类型不符都只能静默忽略，
    /// 绝不 panic、也不得把新实例的态改成别的组件搬来的值。
    #[test]
    fn apply_ignores_unknown_id_and_foreign_payload() {
        let mut reg = WidgetRegistry::new();
        let child = probe(7);
        let mut parent = StateProbe::new(3);
        parent.children.push((21, child.clone()));
        reg.insert(20, Arc::new(Mutex::new(Box::new(parent) as Box<dyn Widget>)));

        reg.apply_runtime_states(vec![
            (999, Box::new(1usize) as RuntimeState),
            (20, Box::new(String::from("不属于本件")) as RuntimeState),
        ]);

        let top = reg.get(20).unwrap();
        let g = top.lock().unwrap();
        let p = g.as_any().downcast_ref::<StateProbe>().unwrap();
        assert_eq!(p.value, 3, "载荷类型不符时不得改动本件");
        assert_eq!(child.lock().unwrap().as_any().downcast_ref::<StateProbe>().unwrap().value, 7);
    }
}

/// M49·H9（advice §15-3）门禁：「有选中语义却没写 `:active` 块」这条告警的**判据与去重**。
///
/// 不捕获日志（调用点在 `create_widget_inner`，每次整树重建都跑，为一条 warn! 引一套日志劫持不划算），
/// 而是直接喂 DSL 建树后的 `Component`：本告警历史上最难核的正是「伪类块落在 `active_attributes`
/// 而非 `attributes`」这条取值口，判据测住了，后面的 `tracing::warn!` 只是一行输出。
#[cfg(test)]
mod missing_active_block_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    fn comp(src: &str) -> Component {
        parse_layout(src).into_iter().next().expect("应解析出一个组件")
    }

    #[test]
    fn lacks_active_block_matches_dsl_declaration() {
        // 只写选中语义、整条没写 `:active` ⇒ 应当告警
        assert!(lacks_active_block(&comp(r#"Button { active: true }"#)), "`active: true` 无 `:active` 块");
        assert!(
            lacks_active_block(&comp(r#"Button { active-group: "g" active-value: "v" }"#)),
            "`active-group` 无 `:active` 块"
        );
        // 写了 `:active` 块就不再是「吃兜底」，哪怕只写了字色
        assert!(
            !lacks_active_block(&comp(r#"Button { active-group: "g" :active { background-color: #409eff } }"#)),
            "显式 `:active` 底色 ⇒ 不报"
        );
        assert!(
            !lacks_active_block(&comp(r#"Button { active-group: "g" :active { color: #ffffff } }"#)),
            "`:active` 只写 color 也算声明过 ⇒ 不报"
        );
        // 无选中语义的普通按钮与本告警无关
        assert!(!lacks_active_block(&comp(r#"Button { text: "普通" }"#)), "无选中语义 ⇒ 不报");
        assert!(
            !lacks_active_block(&comp(r#"Button { background-color: #409eff :hover { color: #ffffff } }"#)),
            "只写 `:hover` 不算声明选中态 ⇒ 不报"
        );
    }

    #[test]
    fn warn_is_emitted_once_per_dsl_position() {
        assert!(should_warn_missing_active("班次|nav|workload"), "首次应当输出");
        assert!(!should_warn_missing_active("班次|nav|workload"), "同一位置重复建树不得刷屏");
        assert!(should_warn_missing_active("班次|nav|critical"), "不同 active-value 视为不同位置");
        assert!(should_warn_missing_active("类型|nav|workload"), "同组不同按钮视为不同位置");
    }
}

/// M51·H11（advice §17）门禁：**集合/选项回灌必须穿透到浮层与页内的子件**。
///
/// 缺陷原貌：登记侧一直是全的（`register_dialog_inner_bindings` 会把子件的 `data:` / `options:`
/// 落进 `options_bindings`），断点在**回灌出口只认主注册表 + 一份手写的容器白名单**，而各处清单
/// 互不一致：List/Tree/Table/Cascader/TreeSelect 只认 Tab/ScrollView/Splitter（⇒ 抽屉里的 `List`
/// 永远收不到行数据），Select options 一支反而只认浮层（⇒ Tab 页里的 `Select` 永远收不到选项）。
/// 标量 `{{}}` 走的是另一条（`set_widget_attr` 早已按宿主 `set_inner_widget_attr` 穿透），故表现为
/// 「同一子件上标量生效、集合静默失效」，看上去像 `data:` 写错了字段名。
/// 现统一到 [`WidgetRegistry::locate_inner_widget`] 这一条数值 id 寻址，本模子逐条钉住历史缺口。
///
/// 刻意不经 DSL/工厂建树：要守的是**注册表的寻址口径**，手工挂子件（口径同
/// `host_scope_content_tests`）比把布局引擎引进来更贴近被测点。
#[cfg(test)]
mod inner_data_host_tests {
    use super::*;
    use crate::component::widget::dialog::{Dialog, DialogChild};
    use crate::component::widget::drawer::Drawer;
    use crate::component::widget::label::Label;
    use crate::component::widget::list::{ListItemData, List};
    use crate::component::widget::repeater::Repeater;
    use crate::component::widget::select::{Select, SelectOption};
    use crate::component::widget::tab::TabControl;

    fn ptr<W: Widget + 'static>(w: W) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(w) as Box<dyn Widget>))
    }

    fn read<T: 'static, R>(p: &WidgetPtr, f: impl FnOnce(&T) -> R) -> R {
        let g = p.lock().unwrap();
        f(g.as_any().downcast_ref::<T>().expect("内部子件类型不符"))
    }

    /// 手工挂一个抽屉内容子件（口径同 `Drawer` 建件路径；本测试只关心 id 寻址，不关心几何）
    fn push_drawer_child(d: &mut Drawer, widget: WidgetPtr, id: u64, tag: &str) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: 0.0,
            base_y: 0.0,
            w: 260.0,
            h: 200.0,
            tag: tag.to_string(),
            click_handler: None,
        });
    }

    /// 同 `push_drawer_child`，对话框侧
    fn push_dialog_child(d: &mut Dialog, widget: WidgetPtr, id: u64, tag: &str) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: 0.0,
            base_y: 0.0,
            w: 320.0,
            h: 160.0,
            tag: tag.to_string(),
            click_handler: None,
        });
    }

    fn rows(n: usize) -> Vec<Box<dyn ListItemData>> {
        (0..n).map(|i| Box::new(format!("第 {i} 行")) as Box<dyn ListItemData>).collect()
    }

    /// 主缺口：抽屉里的 `List` 必须能经 `set_list_data_any` 拿到行数据（改造前只有
    /// Tab/ScrollView/Splitter 三种宿主能穿，浮层静默失效）。
    #[test]
    fn drawer_inner_list_receives_collection_data() {
        let mut reg = WidgetRegistry::new();
        let list = ptr(List::new(20.0, 120.0, 260.0, 200.0));
        let mut d = Drawer::new(0.0, 0.0, 300.0, 600.0, "消息");
        push_drawer_child(&mut d, list.clone(), 21, "List");
        reg.insert(20, ptr(d));

        assert!(
            reg.set_list_data_any(21, rows(3)),
            "抽屉里的 List 应收到行数据（改造前的白名单不认 Dialog/Drawer/FloatLayout）"
        );
        assert_eq!(read::<List, _>(&list, |l| l.item_count), 3, "行数据须真的落到那个 List 上");
        assert!(reg.needs_full_render, "内部子件不在脏区体系内，命中后必须整帧重绘才画得出来");
    }

    /// 互补缺口：Tab 页里的 `Select` 必须能收到 options（`set_select_options` 那支白名单独缺 Tab）。
    #[test]
    fn tab_page_select_receives_options() {
        let mut reg = WidgetRegistry::new();
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        let mut tmpl = Component::new("Select".to_string());
        tmpl.id = 2;
        tab.add_page_with_template("A", tmpl);
        reg.insert(1, ptr(tab));

        let options = vec![SelectOption::new("苹果", "apple"), SelectOption::new("香蕉", "banana")];
        assert!(reg.set_select_options(2, options), "页内 Select 的 options 绑定应能回灌");

        let host = reg.get(1).expect("Tab 宿主应在主注册表");
        let guard = host.lock().unwrap();
        let tabc = guard.as_any().downcast_ref::<TabControl>().expect("id=1 应为 TabControl");
        let sel = tabc.find_widget_by_id(2).expect("页内件应按 component id 命中");
        assert_eq!(read::<Select, _>(&sel, |s| s.options.len()), 2, "选项须落到页内那个 Select 上");
    }

    /// 同模板多页共享 component id 时，回灌必须命中**当前可见页**——这是 TabControl 覆写
    /// [`Widget::inner_widget_by_numeric_id`] 的唯一理由（默认线性查会命中页序首位的隐藏页）。
    #[test]
    fn tab_current_page_wins_for_shared_template_id() {
        let mut reg = WidgetRegistry::new();
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        let mut tmpl = Component::new("Select".to_string());
        tmpl.id = 2;
        tab.add_page_with_template("A", tmpl.clone());
        tab.add_page_with_template("B", tmpl);
        tab.select_page(1);
        reg.insert(1, ptr(tab));

        assert!(reg.set_select_options(2, vec![SelectOption::new("甲", "a")]), "可见页应先被命中");

        let host = reg.get(1).unwrap();
        let guard = host.lock().unwrap();
        let tabc = guard.as_any().downcast_ref::<TabControl>().unwrap();
        // `inner_widget_entries` 按页序交出 ⇒ 第 0 页（隐藏）在前、第 1 页（可见）在后
        let counts: Vec<usize> = tabc
            .inner_widget_entries()
            .iter()
            .filter(|(id, _)| *id == 2)
            .map(|(_, w)| read::<Select, _>(w, |s| s.options.len()))
            .collect();
        assert_eq!(counts.len(), 2, "同模板两页应各有一份 id=2 的实例，实得 {counts:?}");
        assert_eq!(counts, vec![0, 1], "新选项只应落到可见页那一份，隐藏页不得被顶包");
    }

    /// 契约：新增容器**只覆写 `child_widget_entries`** 就自动被回灌覆盖（无需再登记宿主类型）。
    /// 探针件挂在抽屉里 ⇒ 宿主自述那一趟查不到（它只交直接子件），靠全递归兜底命中。
    #[test]
    fn nested_host_owned_child_receives_collection_data() {
        let mut reg = WidgetRegistry::new();
        let list = ptr(List::new(0.0, 0.0, 260.0, 200.0));
        let mut wrapper = InnerProbe::new();
        wrapper.children.push((21, list.clone()));
        let mut d = Drawer::new(0.0, 0.0, 300.0, 600.0, "消息");
        push_drawer_child(&mut d, ptr(wrapper), 22, "InnerProbe");
        reg.insert(20, ptr(d));

        assert!(reg.set_list_data_any(21, rows(2)), "嵌在「宿主的宿主」里的 List 同样要可达（靠 find_widget_deep 兜底）");
        assert_eq!(read::<List, _>(&list, |l| l.item_count), 2, "行数据须落到探针件里的那个 List 上");
    }

    /// `Repeater` 与 List 同属 `data:` 族（旧实现只查顶层），且**类型不符不得当成成功**：
    /// 同一 id 命中了别的组件时返回 false，让上层绑定统计如实反映「没推下去」。
    #[test]
    fn dialog_repeater_receives_data_and_type_mismatch_is_false() {
        let mut reg = WidgetRegistry::new();
        let repeater = ptr(Repeater::new(0.0, 0.0, 320.0, 160.0));
        let label = ptr(Label::new(0.0, 0.0, "占位"));
        let mut dlg = Dialog::new(200.0, 150.0, 400.0, 300.0, "提示");
        push_dialog_child(&mut dlg, repeater.clone(), 31, "Repeater");
        push_dialog_child(&mut dlg, label.clone(), 32, "Label");
        reg.insert(30, ptr(dlg));

        assert!(reg.set_repeater_data(31, rows(4)), "对话框里的 Repeater 也应收到条目");
        assert_eq!(read::<Repeater, _>(&repeater, |r| r.items.len()), 4, "条目须落到那个 Repeater 上");

        reg.needs_full_render = false;
        assert!(!reg.set_list_data_any(32, rows(2)), "命中的是 Label 而非 List ⇒ 必须报未成功");
        assert!(!reg.needs_full_render, "未命中时不得顺手标脏整帧重绘（会让每帧都退化成整屏重合成）");
    }

    /// 自定义容器替身：只覆写 `child_widget_entries`，不借任何真实容器，以免把宿主白名单重写一遍。
    struct InnerProbe {
        children: Vec<(u64, WidgetPtr)>,
    }

    impl InnerProbe {
        fn new() -> Self {
            Self { children: Vec::new() }
        }
    }

    impl Widget for InnerProbe {
        fn render(&self, _render: &mut dyn Render) {}
        fn set_position(&mut self, _x: f32, _y: f32) {}
        fn set_size(&mut self, _width: f32, _height: f32) {}
        fn get_position(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn get_size(&self) -> (f32, f32) {
            (10.0, 10.0)
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn child_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
            self.children.clone()
        }
    }
}
