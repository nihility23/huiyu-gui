//! 通用对话框模块
//! 支持模态/非模态对话框，通过 Overlay 层渲染，可覆盖兄弟组件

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
use crate::event::event::{Event, EventType};
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

/// 对话框结果枚举
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DialogResult {
    None,
    Confirm,
    Cancel,
    Close,
}

/// 关闭对话框按钮的命中区尺寸（× 绘制与命中同源：`close_x = x+width-30`、`close_y = y+5` 起 25×25）
const DIALOG_CLOSE_HIT_SIZE: f32 = 25.0;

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

/// ======================== ：内置按钮 chrome 的几何常量 ========================
///
/// 下面每个数都是**改造前写死在两段绘制/命中代码里的字面量**收口而来的具名版：
/// 缺省档（`button-width: 70`、面板宽 ≥ 170）下 `Dialog::button_slots` 算出的坐标
/// 与改造前的 `x + width - 160` / `x + width - 80` / `y + height - 45` **逐位相等**，
/// 于是本批改判据只动「文字在槽内怎么摆」，不动「槽在面板哪儿」。
///
/// 之所以连间距都开成常量而不是让 `button-width` 连带调间距：`confirm-color` 那类
/// 诉求（红「确定」）不改几何，而改宽度时必须让两颗按钮一起挪，写死间距最容易算歪。
/// 内置按钮缺省宽度（改造前的 `70`）
pub const DIALOG_BUTTON_WIDTH: f32 = 70.0;
/// 内置按钮高度（改造前的 `30`；**未**开放为属性——`button_area_height`(50) 是内容区预留
/// 的同源常量，再开一个高度口会让「按钮」与「为按钮留的带」互相打架）
pub const DIALOG_BUTTON_HEIGHT: f32 = 30.0;
/// 内置按钮缺省字号（改造前的 `14`）
pub const DIALOG_BUTTON_FONT_SIZE: f32 = 14.0;
/// 内置按钮允许的最小宽度：再小就点不着、也放不下任何字（`button-width: 1` 这类误写不至于把
/// 两颗按钮挤成一条线）
pub const DIALOG_BUTTON_MIN_WIDTH: f32 = 40.0;
/// 两按钮之间的水平间距（改造前 `-160` 与 `-80` 之差扣掉宽度后隐含的 `10`）
const DIALOG_BUTTON_GAP: f32 = 10.0;
/// 「取消」右侧留白（改造前隐含的 `10`）
const DIALOG_BUTTON_RIGHT_MARGIN: f32 = 10.0;
/// 按钮下缘到面板下缘的留白（改造前 `-45` 扣掉高度 30 后隐含的 `15`）
const DIALOG_BUTTON_BOTTOM_MARGIN: f32 = 15.0;
/// 量宽不可用时回落的左内边距（改造前写死的 `+10`，见 [`Dialog::centered_text_x`]）
const DIALOG_BUTTON_LEGACY_PAD: f32 = 10.0;

/// 美化档常量：缺省隐藏「取消」，只保留一颗更舒展的圆角「确定」。
/// 需要双按钮时仍可声明 `show-cancel: true`，走上面的 `[DIALOG_BUTTON_*]` 兼容槽位。
/// 单按钮宽（隐藏取消时）
const DIALOG_SOLO_CONFIRM_WIDTH: f32 = 88.0;
/// 单按钮高（与底栏分隔线搭配）
const DIALOG_SOLO_BUTTON_HEIGHT: f32 = 34.0;
/// 单按钮右/下留白
const DIALOG_SOLO_RIGHT_MARGIN: f32 = 20.0;
const DIALOG_SOLO_BOTTOM_MARGIN: f32 = 16.0;
/// 按钮圆角
const DIALOG_BUTTON_RADIUS: f32 = 6.0;
/// 标题栏/底栏 1px 分隔线
const DIALOG_DIVIDER: f32 = 1.0;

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
    ///  最近一次关闭的**来源**：`""`（未关）/ `"x"`（右上角 ×）/ `"mask"`（点遮罩）/
    /// `"escape"`（Esc 键）/ `"program"`（程序侧 `hide()`）。`@close` 语义事件的 value 即此值
    /// （异常空缺时回落 `"close"`），业务可据此分流——例如遮罩关闭先弹「未保存确认」而不是直接丢输入。
    pub close_reason: String,

    pub is_pressed: bool,
    pub is_hovered: bool,

    pub is_dragging: bool,
    /// 是否由用户通过标题栏拖拽过：仅 `true` 时整树重建才回注旧坐标，
    /// 否则一律保留本次布局算出的居中坐标（修复首次定位/窗口尺寸变化后弹框偏心）。
    pub user_dragged: bool,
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
    /// 是否显示内置「取消」按钮（缺省 `false`：只留一颗「确定」；需要双按钮时声明
    /// `show-cancel: true`，命中与绘制两侧同源）。关闭仍可走 × / 遮罩 / Esc，
    /// 且只声明 `@cancel` 的弹框会自动收到 `@close` 回落。
    pub show_cancel: bool,
    /// 是否显示并启用右上角 × 关闭按钮（`closable: false` 隐藏并禁用；遮罩/内置按钮关闭不受影响）
    pub closable: bool,
    /// 点击遮罩（对话框外部）是否关闭（`mask-closable: false` 时只能走 × / 内置按钮关闭）
    pub mask_closable: bool,
    /// 内置「确定」按钮文案（DSL `confirm-text`，缺省「确定」）
    /// 此前文案是两个字面量写死在绘制闭包里，
    /// 「要『关闭』代替『取消』」这类诉求只能整块自绘底栏。
    pub confirm_text: String,
    /// 内置「取消」按钮文案（DSL `cancel-text`，缺省「取消」）
    pub cancel_text: String,
    /// 内置按钮宽度（DSL `button-width`，`None` 取 [`DIALOG_BUTTON_WIDTH`]；两颗同宽）
    pub button_width: Option<f32>,
    /// 内置按钮字号（DSL `button-font-size`，`None` 取 [`DIALOG_BUTTON_FONT_SIZE`]）
    /// 文字居中按此值在 30px 槽内纵向排版，改字号不会让文字掉出按钮。
    pub button_font_size: Option<f32>,
    /// 「确定」按钮底色（DSL `confirm-color`，纯色或渐变；未声明走主题 `primary_color`）
    pub confirm_color: Option<String>,
    /// 「取消」按钮底色（DSL `cancel-color`，纯色或渐变；未声明走主题 `button_bg_normal`）
    pub cancel_color: Option<String>,
    /// 自定义内容子组件（在 Overlay 内渲染、事件下钻转发）
    pub content_children: Vec<DialogChild>,
    /// 内容子件声明的拖拽能力位 `(component.id, draggable, drop_target)`（advice §86 第1项）。
    /// 内容子件不入主注册表，主表 `draggable_ids`/`drop_target_ids` 收不到它们；
    /// 本表随 `build_content_children` 重建、与 `content_children` 同生命周期，由通用钩子
    /// `host_dnd_child_caps` 报给 registry 的 DnD 命中合并。
    pub content_dnd_caps: Vec<(u64, bool, bool)>,
    /// 内容子树的继承底色映射（`component.id → BgSource`）。
    ///
    /// 由 [`build_content_children`](Dialog::build_content_children) 每次重建时重算（seed = 面板自身底色，
    /// 未声明时为主题浮层量），供 `create_and_push`` 逐项注入。与
    /// ScrollView / Tab 内层同构 —— 以前这里是空的，所以弹窗里每条 Label 都退回 `surface_color`（白）。
    pub content_bg_map: std::collections::HashMap<u64, crate::component::widget::label::BgSource>,
    /// 内容区绝对矩形 (x, y, w, h)，用于命中裁剪与重排
    pub content_rect: (f32, f32, f32, f32),
    /// 内容宿主模板：Dialog 内容子件由宿主自持，不进主注册表、也不参与整树重建的
    /// Repeater 增量门。显式打开时由 registry 以「未经 Repeater 展开 / 布局绑定烘值的
    /// 原始 DSL 子树」经 [`Self::set_content_template`] 刷新后再 [`Self::rebuild_content`]，
    /// 避免复用同一弹框时残留上一轮的标题、提示、表单行集与输入框字面值。
    /// 整树重建恢复可见宿主时仅调 `show()`，不重建，以保住刚重放的 `{{}}` 绑定值。
    /// 程序式 `content_children.push` 的用法无模板，`rebuild_content()` 早退不重建。
    pub(crate) content_host: Option<Component>,
    /// Overlay 源 id（事件打标签用，= Dialog 的 component.id）
    pub dialog_id: u64,
    /// 当前聚焦的内容子组件（Input/TextArea 打字/按键转发目标）
    focused_child: Option<WidgetPtr>,
    /// 内容子组件冒泡的语义事件（@click/@change/@input，供 registry 取出后派发）
    pending_events: Vec<Event>,
    /// 最近一次 Overlay **建帧**时捕获的面板矩形快照（x, y, w, h）——绘制侧的「画面真源」。
    ///
    /// 命中侧读的是 live `self.x/y/width/height`，而画面画的是这份快照；拖拽链每帧重登记
    /// Overlay 会把两份对齐，但 `set_position`/`set_size` 这类不改 Overlay 的路径会让二者分叉。
    /// 分叉时遮罩判定若只看 live 矩形，「点在**画出来的**面板内」会被误判成点遮罩、整框消失
    /// （半张表单当场没了）。判据见 [`Dialog::mask_hit_outside`]。
    drawn_rect: std::cell::Cell<Option<(f32, f32, f32, f32)>>,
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
            close_reason: String::new(),
            is_pressed: false,
            is_hovered: false,
            is_dragging: false,
            user_dragged: false,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            drag_start_dialog_x: 0.0,
            drag_start_dialog_y: 0.0,
            title_bar_height: 44.0,
            button_area_height: 50.0,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 10.0,
            show_buttons: true,
            show_cancel: false,
            closable: true,
            mask_closable: true,
            confirm_text: "确定".to_string(),
            cancel_text: "取消".to_string(),
            button_width: None,
            button_font_size: None,
            confirm_color: None,
            cancel_color: None,
            content_children: Vec::new(),
            content_dnd_caps: Vec::new(),
            content_bg_map: std::collections::HashMap::new(),
            content_rect: (0.0, 0.0, 0.0, 0.0),
            content_host: None,
            dialog_id: 0,
            focused_child: None,
            pending_events: Vec::new(),
            drawn_rect: std::cell::Cell::new(None),
        }
    }

    pub fn set_content(&mut self, content: &str) {
        self.content = content.to_string();
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.result = DialogResult::None;
        // 上一轮的关闭来源不再带入本轮（@close value 以本轮实际关闭路径为准）
        self.close_reason.clear();
        // 显示时按当前对话框原点重排内容子组件绝对坐标（首次布局或上次隐藏后坐标复位）
        // ⚠ 此处**不**重建内容子件：整树重建收尾会先重放 `{{}}` 绑定、再经
        // `apply_runtime_states` 恢复可见宿主并调本方法；若在此重建会把刚推入的模型值清回 DSL 初值。
        // 显式显示路径（show_dialog / show_overlay_host）在调用本方法前由 registry 触发 `rebuild_content()`。
        self.position_children();
    }

    /// 由当前面板矩形推导内容区绝对矩形 `(cx, cy, cw, ch)`。
    /// 建树期与 `show()` 重录共用同一算式，避免运行期 `height: {{...}}px` 变更后
    /// 沿用旧内容高度导致底部字段压到按钮带。
    pub fn content_area_rect(&self) -> (f32, f32, f32, f32) {
        const PAD: f32 = 20.0;
        let cx = self.x + PAD;
        let cy = self.y + self.title_bar_height;
        let cw = (self.width - 2.0 * PAD).max(0.0);
        let reserved_bottom = if self.show_buttons { self.button_area_height } else { PAD };
        let ch = (self.height - self.title_bar_height - reserved_bottom).max(0.0);
        (cx, cy, cw, ch)
    }

    /// 显示前按最新模板重建自定义内容子件（保留各子件的 component id，故主表的
    /// `attr_bindings` 仍指向新实例；随后回调收尾会把当前模型值推入）。
    /// 程序式构造（无 `content_host`）早退，保持既有行为。
    /// 由工厂在显式显示前以「未经 Repeater 烘值的原始 DSL 子树」刷新模板：
    /// `build_content_children` 拿到的组件树可能已被 `expand_repeaters_in` 烘成上一轮字面值，
    /// 直接拿它重录会把上一轮表单输入值带进新一轮。只读模板、不动当前子件。
    pub(crate) fn set_content_template(&mut self, host: &Component) {
        self.content_host = Some(host.clone());
    }

    pub(crate) fn rebuild_content(&mut self) {
        let Some(host) = self.content_host.clone() else { return; };
        self.focused_child = None;
        self.pending_events.clear();
        let (cx, cy, cw, ch) = self.content_area_rect();
        self.build_content_children(&host, cx, cy, cw, ch);
    }

    pub fn hide(&mut self) {
        // 程序侧 `hide()`（含 visible 绑定置 false）也是一条关闭来源；
        // × / 遮罩 / Esc 三个出口会先行写自己的来源，走到这里已被覆盖、不回落。
        if self.close_reason.is_empty() {
            self.close_reason = "program".to_string();
        }
        self.is_visible = false;
        self.is_dragging = false;
        // 关闭时清除内容子组件的输入焦点，避免残留在隐藏面板里
        self.clear_focus();
    }

    // ======================== ：内置按钮几何出口 ========================

    /// 生效的内置按钮宽度（`button-width` 未声明时取 [`DIALOG_BUTTON_WIDTH`]）。
    /// 这里只钳下限；上限要看面板宽，故留给 `Self::button_slots`。
    pub fn button_width_px(&self) -> f32 {
        self.button_width.unwrap_or(DIALOG_BUTTON_WIDTH).max(DIALOG_BUTTON_MIN_WIDTH)
    }

    /// 生效的内置按钮字号（`button-font-size` 未声明时取 [`DIALOG_BUTTON_FONT_SIZE`]）。
    /// 下限 6 是防止 `button-font-size: 0` 让纵向居中算式退化（`(30-0)/2` 会把文字推到槽底）。
    pub fn button_font_px(&self) -> f32 {
        self.button_font_size.unwrap_or(DIALOG_BUTTON_FONT_SIZE).max(6.0)
    }

    /// 内置「确定 / 取消」两颗按钮的槽位——**命中侧与绘制侧的唯一几何出口**。
    ///
    /// 返回 `(确定 x, 确定 y, 取消 x, 取消 y, 实际宽度)`。改造前这两段各写一份
    /// `x + width - 160` / `x + width - 80`（框架 `dialog.rs`），文案居中改造必须让命中区
    /// 跟着槽位一起走，否则会出现「字画在中间、鼠标点在左边」——比原来的偏左难查一个量级。
    ///
    /// 面板原点/尺寸由调用方传入而不是取 `self`：绘制侧用的是 Overlay 闭包**建帧时**的快照，
    /// 标题栏拖拽后二者本就会分叉（改造前既有语义，本函数只统一「按钮相对面板右下角」的算式）。
    ///
    /// 缺省档逐位等于改造前（`bw=70` 时 `confirm_x = x+width-160`、`cancel_x = x+width-80`、
    /// `y = y+height-45`）；面板过窄时收缩宽度而非让按钮溢出左缘——改造前 `确定` 会画到框外，
    /// 那属另一处缺陷，收缩只在面板宽 < `2*70+20` 时发生，正常对话框碰不到。
    fn button_slots(x: f32, y: f32, width: f32, height: f32, want_bw: f32) -> (f32, f32, f32, f32, f32) {
        let fit = (width - DIALOG_BUTTON_GAP - DIALOG_BUTTON_RIGHT_MARGIN).max(0.0) / 2.0;
        let bw = want_bw.max(DIALOG_BUTTON_MIN_WIDTH).min(fit);
        let by = y + height - DIALOG_BUTTON_HEIGHT - DIALOG_BUTTON_BOTTOM_MARGIN;
        let cancel_x = x + width - bw - DIALOG_BUTTON_RIGHT_MARGIN;
        let confirm_x = cancel_x - bw - DIALOG_BUTTON_GAP;
        (confirm_x, by, cancel_x, by, bw)
    }

    /// 缺省单按钮（隐藏「取消」时）的槽位——命中侧与绘制侧唯一几何出口。
    /// 返回 `(x, y, w, h)`；右对齐、比双按钮档更舒展，且不依赖 `button_width`（未声明时才取 88）。
    fn confirm_only_slot(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> (f32, f32, f32, f32) {
        let want = self.button_width.unwrap_or(DIALOG_SOLO_CONFIRM_WIDTH);
        let max_w = (width - 2.0 * DIALOG_SOLO_RIGHT_MARGIN).max(DIALOG_BUTTON_MIN_WIDTH);
        let bw = want.max(DIALOG_BUTTON_MIN_WIDTH).min(max_w);
        let bx = x + width - bw - DIALOG_SOLO_RIGHT_MARGIN;
        let by = y + height - DIALOG_SOLO_BUTTON_HEIGHT - DIALOG_SOLO_BOTTOM_MARGIN;
        (bx, by, bw, DIALOG_SOLO_BUTTON_HEIGHT)
    }

    /// 按钮文字在槽内的**水平居中起点**（ +）。
    ///
    /// 改造前写死 `box_x + 10`：70 宽槽里 14 号两个 CJK 字约 28，居中起点应是 `+21`，
    /// 于是左留 10、右留 32，观感就是「文字贴左、右边空一大截」。同一份界面里 `Button`
    /// 一直是正的（走 `render.get_text_width` 量宽，见 `button.rs` 的 `start_x` 算式）
    /// ⇒ 框架本就有量宽能力，只是 Dialog 这两段没用它。
    ///
    /// 兜底：量宽返回**非有限值 / ≤0 / 宽出槽位**时回落旧的 `+10`，而不是回落到居中——
    /// 「修居中」不能给量宽不可用的后端添一处新错位；文字超宽时居中会把起点推到槽外（负偏移），
    /// 贴左至少与改造前逐位一致。
    fn centered_text_x(render: &dyn Render, text: &str, box_x: f32, box_w: f32, font_size: f32) -> f32 {
        let measured = render.get_text_width(text, font_size);
        if !measured.is_finite() || measured <= 0.0 || measured > box_w {
            return box_x + DIALOG_BUTTON_LEGACY_PAD;
        }
        box_x + (box_w - measured) / 2.0
    }

    /// 文字在槽内的纵向起点（`Text` 的 y 是文字**顶部**，同 `button.rs` 的 `text_y` 口径）。
    /// 改造前写死 `+7`：14 号字在 30 槽里居中应为 `(30-14)/2 = 8`，那 1px 就是「字偏上」的本体。
    fn centered_text_y(box_y: f32, font_size: f32) -> f32 {
        Self::centered_text_y_in(box_y, DIALOG_BUTTON_HEIGHT, font_size)
    }

    /// 任意槽高的纵向居中起点（单按钮档用 34px 高槽）。
    fn centered_text_y_in(box_y: f32, box_h: f32, font_size: f32) -> f32 {
        box_y + (box_h - font_size) / 2.0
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
            && mx >= close_x && mx <= close_x + DIALOG_CLOSE_HIT_SIZE && my >= close_y && my <= close_y + DIALOG_CLOSE_HIT_SIZE
        {
            self.result = DialogResult::Close;
            self.close_reason = "x".to_string();
            self.hide();
            return Some(DialogResult::Close);
        }

        // 内置确定/取消按钮（仅 show_buttons 时命中；隐藏时该区域让位给内容）
        // 槽位与 Overlay 绘制侧同取 [`Self::button_slots`]：改宽度 / 改居中都不会
        // 让命中区跟丢画面——改造前这里与绘制侧各写一份常量，是同一处「两处同步」隐患的现场。
        if self.show_buttons {
            if self.show_cancel {
                let (confirm_x, confirm_y, cancel_x, cancel_y, bw) =
                    Self::button_slots(self.x, self.y, self.width, self.height, self.button_width_px());
                if mx >= confirm_x && mx <= confirm_x + bw && my >= confirm_y && my <= confirm_y + DIALOG_BUTTON_HEIGHT {
                    self.result = DialogResult::Confirm;
                    self.hide();
                    return Some(DialogResult::Confirm);
                }
                if mx >= cancel_x && mx <= cancel_x + bw && my >= cancel_y && my <= cancel_y + DIALOG_BUTTON_HEIGHT {
                    self.result = DialogResult::Cancel;
                    self.hide();
                    return Some(DialogResult::Cancel);
                }
            } else {
                let (bx, by, bw, bh) =
                    self.confirm_only_slot(self.x, self.y, self.width, self.height);
                if mx >= bx && mx <= bx + bw && my >= by && my <= by + bh {
                    self.result = DialogResult::Confirm;
                    self.hide();
                    return Some(DialogResult::Confirm);
                }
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
        // 判据用 [`Dialog::mask_hit_outside`]——点落在**绘制侧**面板内绝不算遮罩点击，
        // 绘制快照与 live 分叉时宁可保持打开（误关的代价是半张表单没了，多点一次 × 的代价是零）。
        if self.is_modal {
            if self.mask_closable && self.mask_hit_outside(mx, my) {
                self.result = DialogResult::Close;
                self.close_reason = "mask".to_string();
                self.warn_mask_close(mx, my);
                self.hide();
                return Some(DialogResult::Close);
            }
            return None;
        }

        // 非模态对话框点击外部关闭（同受 mask_closable 管，判据同模态：）
        if self.mask_closable && self.mask_hit_outside(mx, my) {
            self.result = DialogResult::Close;
            self.close_reason = "mask".to_string();
            self.warn_mask_close(mx, my);
            self.hide();
            return Some(DialogResult::Close);
        }

        None
    }

    ///  遮罩关闭判据。点必须落在 **live 与绘制快照两份面板矩形之外**才可能算遮罩点击——
    ///
    /// - 只看 live 矩形（改造前行为）：`set_position`/`set_size` 等不改 Overlay 的路径会让画面
    ///   停在旧快照上，「点在画出来的面板内、却在 live 矩形外」被误判成点遮罩 ⇒ 整框消失丢输入；
    /// - 两份矩形之外才关：画面与命中任一份说「点在框里」，就保持打开。绘制快照缺省（从未建帧，
    ///   纯程序态点击）回落旧行为（只看 live）。
    fn mask_hit_outside(&self, mx: f32, my: f32) -> bool {
        let outside_live = mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height;
        if !outside_live {
            return false;
        }
        match self.drawn_rect.get() {
            Some((dx, dy, dw, dh)) => mx < dx || mx > dx + dw || my < dy || my > dy + dh,
            None => true,
        }
    }

    ///  真按遮罩关闭时自报一条 `warn!`（含点击坐标与两份面板矩形）——
    /// 「框自己没了」这类报障不再只能靠用户描述，日志里直接能对账。
    fn warn_mask_close(&self, mx: f32, my: f32) {
        tracing::warn!(
            "Dialog closed by mask click at ({}, {}); drawn panel = {:?}, live panel = ({}, {}, {}, {}), modal = {}",
            mx, my, self.drawn_rect.get(), self.x, self.y, self.width, self.height, self.is_modal
        );
    }

    ///  `@close` 语义事件的 value（= [`Dialog::close_reason`]，空缺回落 `"close"`）。
    /// 业务在 `@close` 回调里读 `event.value` 即得关闭来源（`"x"` / `"mask"` / `"escape"` / `"program"`）。
    pub fn close_event_value(&self) -> String {
        if self.close_reason.is_empty() {
            "close".to_string()
        } else {
            self.close_reason.clone()
        }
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
            // 与 Button 同口径派发 Click，value=handler（走 WidgetFactory 的 handler 名兜底路由）。
            // 未声明 `@click` 者仍吞掉点击，防止误触模态遮罩关闭。
            if let Some(h) = handler {
                self.pending_events.push(Event::new(EventType::Click, cid).with_value(h));
            }
            return true;
        }
        false
    }

    pub fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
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
            if moved {
                self.user_dragged = true;
            }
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
        // 本帧画面用的面板矩形同步登记为「绘制侧真源」，遮罩判定据此避开
        // 「画在快照、判在 live」的分叉误关（见 [`Dialog::mask_hit_outside`]）。
        self.drawn_rect.set(Some((x, y, width, height)));
        let title = self.title.clone();
        let content = self.content.clone();
        let is_modal = self.is_modal;
        let title_bar_height = self.title_bar_height;
        let button_area_height = self.button_area_height;
        let _is_hovered = self.is_hovered;
        let _is_dragging = self.is_dragging;
        let border_radius = self.border_radius.max(0.0);
        // 面板背景/边框：支持纯色与渐变（渐变时边框改走一次描边）。
        let bg_opt = self.background_color.clone();
        let border_opt = self.border_color.clone();
        let bw_opt = self.border_width;
        // 是否绘制内置确定/取消按钮
        let show_buttons = self.show_buttons;
        let show_cancel = self.show_cancel;
        let solo_confirm_slot = self.confirm_only_slot(x, y, width, height);
        // 内置按钮的可配面按**建帧快照**捕获——Overlay 的绘制闭包
        // 拿不到宿主自身，故文案/宽度/字号/底色都在这里定稿。运行期 `set_attr` 改这些字段
        // 要等下一次重录（重新 show 或整树重建）才见得到像素，边界写在 documents/zh/dialog.md。
        let confirm_label = self.confirm_text.clone();
        let cancel_label = self.cancel_text.clone();
        let btn_width = self.button_width_px();
        let btn_font = self.button_font_px();
        let confirm_color = self.confirm_color.clone();
        let cancel_color = self.cancel_color.clone();
        // 是否绘制右上角 × 关闭按钮
        let closable = self.closable;
        // 自定义内容子组件：克隆其 WidgetPtr（Arc 廉价克隆），在 Overlay 内按绝对坐标自绘。
        // Widget: Send 且 WidgetPtr = Arc<Mutex<Box<dyn Widget>>> 可 Send → 允许捕获进闭包。
        // 连 id 一起捕获——内层子件各自的 `opacity` 要独立生效，而 Overlay 渲染闭包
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

            let radius = Radius::new_with_same(Unit::Px(border_radius as i32));

            // 柔和投影（两层半透明圆角，把面板从遮罩里托起来）
            if border_radius > 0.0 {
                for (off, alpha) in [(6.0_f32, 18_u8), (3.0_f32, 26_u8)] {
                    let shadow_rect = Rectangle::new_with_radius(
                        (x + off) as i32, (y + off) as i32, width as i32, height as i32,
                        radius,
                    );
                    render.draw_shape(Shape::Rectangle(ShapeAttr(shadow_rect, DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(0, 0, 0, alpha)))))));
                }
            }

            // 对话框主体（圆角）
            let bg_style = bg_opt.clone().unwrap_or(ColorStyle::Color(theme.dialog_bg_color));
            let dialog_rect = if border_radius > 0.0 {
                Rectangle::new_with_radius(x as i32, y as i32, width as i32, height as i32, radius)
            } else {
                Rectangle::new(x as i32, y as i32, width as i32, height as i32)
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style)))));

            // 标题栏：浅灰底 + 上缘圆角 + 1px 分隔线
            let title_rect = if border_radius > 0.0 {
                Rectangle::new_with_radius(x as i32, y as i32, width as i32, title_bar_height as i32, radius)
            } else {
                Rectangle::new(x as i32, y as i32, width as i32, title_bar_height as i32)
            };
            let title_bg = DrawAttr::new().fill_attr(FillAttr::new()
                .color_style(ColorStyle::Color(theme.dialog_title_bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(title_rect, title_bg.clone())));
            if border_radius > 0.0 {
                // 抹平标题栏下缘圆角，仅保留上缘圆角
                let square = Rectangle::new(
                    x as i32, (y + title_bar_height - border_radius).max(y) as i32,
                    width as i32, border_radius as i32,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(square, title_bg)));
            }
            let header_divider = Rectangle::new(
                x as i32, (y + title_bar_height - DIALOG_DIVIDER) as i32,
                width as i32, DIALOG_DIVIDER as i32,
            );
            render.draw_shape(Shape::Rectangle(ShapeAttr(header_divider, DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));

            // 边框：默认圆角档靠投影 + 分隔线立层次；显式声明 border-color / border-width 时照旧绘制
            if border_opt.is_some() || bw_opt.is_some() {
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
            }

            // 标题文本（20px 左内边距，15px 字号，与内容区对齐）
            let title_text = Text::new((x + 20.0) as i32, (y + (title_bar_height - 16.0) / 2.0) as i32, title.clone())
                .with_font(Font::new(theme.font_family.clone(), 15.0));
            render.draw_shape(Shape::Text(ShapeAttr(title_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));

            // 关闭按钮 (X)（`closable: false` 时整块不绘）
            if closable {
                let close_x = x + width - 30.0;
                let close_y = y + (title_bar_height - 16.0) / 2.0;
                let close_size = 5.0_f32;
                let close_cx = close_x + 12.0;
                let close_cy = close_y + 8.0;
                let close_color = theme.input_placeholder_color;
                let line_draw_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(close_color)));
                let line1 = Line {
                    p1: Point::new((close_cx - close_size) as i32, (close_cy - close_size) as i32),
                    p2: Point::new((close_cx + close_size) as i32, (close_cy + close_size) as i32),
                    width: 2.0,
                    color: close_color,
                };
                let line2 = Line {
                    p1: Point::new((close_cx + close_size) as i32, (close_cy - close_size) as i32),
                    p2: Point::new((close_cx - close_size) as i32, (close_cy + close_size) as i32),
                    width: 2.0,
                    color: close_color,
                };
                render.draw_shape(Shape::Line(ShapeAttr(line1, line_draw_attr.clone())));
                render.draw_shape(Shape::Line(ShapeAttr(line2, line_draw_attr)));
            }

            // 内容文本
            let content_text = Text::new((x + 20.0) as i32, (y + title_bar_height + 15.0) as i32, content.clone())
                .with_font(Font::new(theme.font_family.clone(), 14.0));
            render.draw_shape(Shape::Text(ShapeAttr(content_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));

            // 底栏分隔线（仅 show_buttons）
            if show_buttons {
                let foot_divider = Rectangle::new(
                    x as i32, (y + height - button_area_height) as i32,
                    width as i32, DIALOG_DIVIDER as i32,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(foot_divider, DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));

                let confirm_paint = confirm_color.as_ref()
                    .map(|s| crate::ui::gradient_util::resolve_paint(Some(s), theme.primary_color))
                    .unwrap_or(ColorStyle::Color(theme.primary_color));
                let btn_radius = Radius::new_with_same(Unit::Px(DIALOG_BUTTON_RADIUS as i32));

                let draw_confirm = |render: &mut dyn Render, bx: f32, by: f32, bw: f32, bh: f32| {
                    let rect = Rectangle::new_with_radius(
                        bx as i32, by as i32, bw as i32, bh as i32, btn_radius,
                    );
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(confirm_paint.clone())))));
                    let text = Text::new(
                        Dialog::centered_text_x(&*render, &confirm_label, bx, bw, btn_font) as i32,
                        Dialog::centered_text_y_in(by, bh, btn_font) as i32,
                        confirm_label.clone(),
                    ).with_font(Font::new(theme.font_family.clone(), btn_font));
                    render.draw_shape(Shape::Text(ShapeAttr(text, DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_primary_color))))));
                };

                if show_cancel {
                    let (confirm_x, confirm_y, cancel_x, cancel_y, btn_w) =
                        Dialog::button_slots(x, y, width, height, btn_width);
                    draw_confirm(render, confirm_x, confirm_y, btn_w, DIALOG_BUTTON_HEIGHT);

                    // 兼容档的「取消」：圆角描边按钮（不再是白底无框的裸文字）
                    let cancel_paint = cancel_color.as_ref()
                        .map(|s| crate::ui::gradient_util::resolve_paint(Some(s), theme.button_bg_normal))
                        .unwrap_or(ColorStyle::Color(theme.button_bg_normal));
                    let cancel_border = Rectangle::new_with_radius(
                        cancel_x as i32, cancel_y as i32, btn_w as i32, DIALOG_BUTTON_HEIGHT as i32,
                        btn_radius,
                    );
                    render.draw_shape(Shape::Rectangle(ShapeAttr(cancel_border, DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.button_border_normal))))));
                    let cancel_rect = Rectangle::new_with_radius(
                        (cancel_x + 1.0) as i32, (cancel_y + 1.0) as i32,
                        (btn_w - 2.0) as i32, (DIALOG_BUTTON_HEIGHT - 2.0) as i32,
                        Radius::new_with_same(Unit::Px((DIALOG_BUTTON_RADIUS - 1.0).max(0.0) as i32)),
                    );
                    render.draw_shape(Shape::Rectangle(ShapeAttr(cancel_rect, DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(cancel_paint)))));
                    let cancel_text = Text::new(
                        Dialog::centered_text_x(&*render, &cancel_label, cancel_x, btn_w, btn_font) as i32,
                        Dialog::centered_text_y(cancel_y, btn_font) as i32,
                        cancel_label.clone(),
                    ).with_font(Font::new(theme.font_family.clone(), btn_font));
                    render.draw_shape(Shape::Text(ShapeAttr(cancel_text, DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.button_text_color))))));
                } else {
                    let (bx, by, bw, bh) = solo_confirm_slot;
                    draw_confirm(render, bx, by, bw, bh);
                }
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
    /// `gravity`/`justify-content` 声明只写在宿主身上。若只传切片，
    /// 「`Dialog { Label; Label; gravity: center }`」这类声明会再次沦为静默无效——
    /// 正是 G1b 要消灭的缺陷类。单子容器那条路径不受影响，容器级声明仍取容器自己。
    pub fn build_content_children(&mut self, host: &Component, cx: f32, cy: f32, cw: f32, ch: f32) {
        // 记下含运行期最新绑定值的宿主模板，供 `show()` 每次重录内容子件
        self.content_host = Some(host.clone());
        let children = &host.children;
        self.content_rect = (cx, cy, cw, ch);
        self.content_children.clear();
        self.content_dnd_caps.clear();
        // 宿主子件不走主递归，继承底色必须在本层重建时重算一次。
        // 放在 `is_empty` 早退之前：重建后旧 id 必须随之失效，留旧表会比留空表更难查。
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

    /// 布局容器是否必须建出自身 Widget 并登记为 `DialogChild`。
    ///
    /// 0.1.16 修复：此前 `emit_subtree` 对 `VLayout/HLayout` 只递归布置其子件，
    /// 容器自身不建件 ⇒ 写在卡片容器上的 `border-color: {{skin_dark_border}}`、
    /// `background-color: "var(--surface-alt)"` 等外观属性既无人绘制，绑定回灌在
    /// `Dialog::set_inner_widget_attr` 中也永远 MISS（表现为主题卡片选中边框不变色）。
    /// 仅在容器声明了外观属性或 `{{}}` 绑定时补建件，避免给纯排版容器平白增加绘制开销。
    fn needs_container_widget(c: &Component) -> bool {
        const PAINT_ATTRS: [&str; 6] = [
            "background",
            "background-color",
            "border-color",
            "border-width",
            "border-radius",
            "box-shadow",
        ];
        c.attributes.iter().any(|(k, v)| {
            PAINT_ATTRS.contains(&k.as_str())
                || matches!(v, AttrValue::Interpolation(_))
                || matches!(v, AttrValue::Expression(_))
                || matches!(v, AttrValue::Template(t) if t.contains("{{"))
        })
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
            // 容器自身先于其子件登记：overlay 按 content_children 顺序绘制，
            // 容器背景/边框在后、子件在前，不会被子件遮盖。
            if Self::needs_container_widget(c) {
                self.create_and_push(c, x, y, w, h);
            }
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            // 四边内边距与主布局引擎同源（此前只认 `padding` 简写，页面上写的
            // `padding-left/top/right/bottom` 在对话框内容里静默失效）。
            let (pl, pt, pr, pb) = layout_util::padding(c);
            self.emit_vertical(EmitVerticalArgs { container: c, kids: &c.children, x: x + pl, y: y + pt, w: (w - pl - pr).max(0.0), h: (h - pt - pb).max(0.0), space, chain: _chain });
        } else if tag == "HLayout" {
            if Self::needs_container_widget(c) {
                self.create_and_push(c, x, y, w, h);
            }
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            let (pl, pt, pr, pb) = layout_util::padding(c);
            self.emit_horizontal(EmitHorizontalArgs { container: c, kids: &c.children, x: x + pl, y: y + pt, w: (w - pl - pr).max(0.0), h: (h - pt - pb).max(0.0), space, chain: _chain });
        } else if layout_util::is_stack_family(tag) {
            // 同族扩散面：叠放族此前在本白名单里没有分支 ⇒ 一路掉到下面的叶子分支，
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
    /// 主轴（垂直）消费 `justify-content`、交叉轴（水平）消费 `gravity`/`h-align`，
    /// 取值与算式走主引擎同一出口（[`layout_util::justify`] / [`layout_util::h_shift`]）——
    /// 此前这里只做 space/weight/padding，子件恒贴内容框左上角，同一份声明写在顶层 VLayout
    /// 上却由 `locate.rs` 生效。缺省档（未声明时的 `(0, 0)` 与 `"left"`）逐字等于改造前行为：
    /// 未写宽度的子件本就撑满内容框，`h_shift` 无余量可移，恒返 0。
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
            // 先定交叉轴宽度，再量主轴高度：`height: wrap_content` 的多行 Label 需要
            // **实际落位宽度**才能算准行数（`size_or` 的无上下文版本会让多行说明文字
            // 回退单行高、溢出压到后续兄弟，见 [`layout_util::size_or_w`] 注释）。
            let child_w = if Self::is_match_parent(kid, "width") { w } else { layout_util::size_or(kid, "width", w) };
            let child_h = if Self::is_match_parent(kid, "height") {
                h
            } else if let Some(wt) = Self::attr_weight(kid, "weight") {
                if total_weight > 0.0 { weight_available * wt / total_weight } else { 0.0 }
            } else {
                layout_util::size_or_w(kid, "height", child_w, if n == 1 { h } else { 32.0 })
            };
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
    /// 子件尺寸一律经 `layout_util::size_or`：显式像素 > `wrap_content` 内容测量（与主布局
    /// 引擎同源）> 兜底值。把 `wrap_content` 当成「没写宽度」落到 80/40，会让文字类子件
    /// （如内联文字 Switch）在对话框里被截断并与兄弟重叠。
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
            // 高度带宽度上下文测量（多行 Label 的 wrap_content 高需要落位宽度，
            // 与 [`Self::emit_vertical`] 同口径）。
            let child_h = if Self::is_match_parent(kid, "height") { h } else { layout_util::size_or_w(kid, "height", child_w, h) };
            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）。
            if placed > 0 {
                child_x += space + extra_gap;
            }
            let child_y = y + layout_util::v_shift(kid, container, "top", h, child_h);
            self.emit_subtree(kid, child_x, child_y, child_w, child_h, chain);
            child_x += child_w;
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
            // 主递归在 `widget_factory.rs` 建完件就调这个注入函数，
            // 而浮层宿主的建件链不经过那里 ⇒ 继承链在弹窗门口断掉（弹窗里每条 Label 自带白底）。
            // 与 ScrollView / Tab 内层同构：建件后按 id 查表注入，不要求宿主内嵌套递归再传上下文。
            crate::component::widget::widget_trait::apply_inherited_bg(&widget, c, &self.content_bg_map);
            let click_handler = match c.attributes.get("@click") {
                Some(AttrValue::String(s)) => Some(s.clone()),
                _ => None,
            };
            // §86 第1项：登记内容子件的 DnD 能力位，供拖拽总线的坐标命中合并（见 host_dnd_child_caps）。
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

    /// 把内容子组件按当前对话框原点重排到绝对坐标（show / 拖拽后 / resize 重建后调用）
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

    /// 下钻设置内容子组件属性（{{}} 绑定推送到 Dialog 内部组件时经 registry 兜底调用）
    ///
    /// `text` 推送到**多行 Label** 时额外触发一次重排（`Self::reflow_after_text_change`）：
    /// 绑定文本（如 ecg-mis VIP 密码框的 `{{vip_pwd_hint}}` / `{{vip_pwd_error}}`）在建件期
    /// 还是 `Interpolation`、拿不到真实内容，盒高按单行（或兜底）落位；文本在开框前后才
    /// 经本口推入，若只改字符串不重排，说明文字按真实宽度软换行后溢出盒外、压到后续
    /// 兄弟（输入框）——正是「解锁布局不正常」的另一半根因（2026-11-25）。
    pub fn set_inner_widget_attr(&mut self, widget_id: u64, attr_name: &str, value: &str) -> bool {
        let Some(idx) = self.content_children.iter().position(|dc| dc.id == widget_id) else {
            return false;
        };
        if let Ok(mut w) = self.content_children[idx].widget.lock() {
            crate::component::widget::widget_trait::set_widget_attr_with_common(&mut **w, attr_name, value);
        }
        if attr_name == "text" {
            self.reflow_after_text_change(idx);
        }
        true
    }

    /// 文本推入后的多行 Label 重排：重估该子件盒高，变化时同步改自身矩形并整体平移
    /// 其后所有兄弟。单行 Label / 非 Label 子件（Input 打字回写等）不重排（零回归）。
    ///
    /// 行数估算与主布局 `calculate_content_size_with_context` 同源（同一份
    /// `estimate_multiline_line_count`），行高与 `Label::effective_line_height` 同源；
    /// 随后的 Overlay 重注册由 registry 侧 `set_inner_attr_penetrating` 的 Dialog 臂统一做。
    fn reflow_after_text_change(&mut self, idx: usize) {
        let new_h = {
            let Ok(w) = self.content_children[idx].widget.lock() else { return; };
            let Some(label) = w.as_any().downcast_ref::<crate::component::widget::label::Label>() else { return; };
            if !label.multiline {
                return;
            }
            let line_height = label.effective_line_height();
            let lines = huiyu_gui_ui::tree::locate::estimate_multiline_line_count(
                &label.text, label.font_size, label.width.max(1.0));
            lines * line_height
        };
        let old_h = self.content_children[idx].h;
        if (new_h - old_h).abs() < 0.5 {
            return;
        }
        let dy = new_h - old_h;
        let child_w = self.content_children[idx].w;
        self.content_children[idx].h = new_h;
        // 盒高变化同步进控件自身（渲染背景框 / 后续命中都用控件矩形）
        if let Ok(mut w) = self.content_children[idx].widget.lock() {
            w.set_size(child_w, new_h);
        }
        // 其后兄弟整体平移，随后统一按面板原点重排绝对坐标
        for dc in &mut self.content_children[idx + 1..] {
            dc.base_y += dy;
        }
        self.position_children();
    }

    /// 清除内容子组件的输入焦点
    fn clear_focus(&mut self) {
        self.clear_focus_except(None);
    }

    /// 清除除 `keep` 外所有内容子组件的输入焦点（同一时刻只有一个输入源）
    fn clear_focus_except(&mut self, keep: Option<&WidgetPtr>) {
        // 提交旧聚焦 Input/TextArea 的失焦语义（@change 由 registry 侧不处理，保持简单：仅清 is_focused）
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

    // ---- 属性读取辅助（镜像 tab.rs / locate.rs 的 px/weight/match_parent 语义）----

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

impl Widget for Dialog {
    /// 交出内容区全部子件，供运行期态快照/回注递归下钻。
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

    ///  交出内容区命中可聚焦白名单的子件 id（供模态焦点域 `scope_ids`）：按内容子件**树序**，
    /// 命中 `focus_util::is_focusable_tag` 者入列；子件再套容器时下钻其 `focusable_inner_ids`——
    /// 浮层内部件**不进主注册表**，K1 的 `collect_focus_chain` 收不到，只能经本钩子交出（判据 1 封闭作用域来源）。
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
    /// 因而对话框内不再需要逐类型 downcast 转发（子件自己的下拉/日期浮层也自动能用）。
    fn host_content_children(&self) -> Vec<(u64, WidgetPtr)> {
        self.content_children.iter().map(|dc| (dc.id, dc.widget.clone())).collect()
    }

    /// 命中口径与 `Self::hit_content_child` 逐字一致：子件坐标已是窗口绝对坐标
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
        let moved = (self.x - x).abs() > f32::EPSILON || (self.y - y).abs() > f32::EPSILON;
        self.x = x;
        self.y = y;
        // 程序化/布局驱动的位置更新：坐标重新归布局管，重建回注不得再拿旧拖拽位覆盖
        self.user_dragged = false;
        // 宿主移动后内容子件绝对坐标随之重排（拖拽链在 handle_mouse_move 里
        // 已自带 position_children；这里是 `set_position` 这条程序化路径的同步口）。
        if moved {
            self.position_children();
        }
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

    /// 内置按钮 chrome 的可配面。运行期 `set_attr`（含 `{{}}`
    /// 绑定重放）与工厂臂读的是同一批字段，未识别项一律回落 `widget_common_attr`，
    /// 故 `width`/`height` 这类几何分支不受本 override 影响。
    ///
    /// ⚠ **生效时机**必须写清（不是客套话，是这条通道的真实边界）：Overlay 的绘制闭包在
    /// **建帧 / 重新 show** 时按值快照这些字段（见 [`Self::create_overlay_entry`]），所以
    /// 「已经开着的对话框」中途改文案不会立刻换像素，下一次 `show` 或整树重建才生效。
    /// 之所以不做「运行期即时重录 Overlay」：`set_attr` 的签名里拿不到宿主所在的
    /// `WidgetRegistry`，要即时生效就得把注册表透进所有组件的 `set_attr`——那是比本诉求大
    /// 一个量级的改造。命中侧不受此限制（每次都实读 `self`），不会出现「看不见但点得到」。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "confirm-text" => self.confirm_text = value.to_string(),
            "cancel-text" => self.cancel_text = value.to_string(),
            "show-cancel" => self.show_cancel = value != "false" && value != "0",
            "button-width" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.button_width = Some(v);
                }
            }
            "button-font-size" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.button_font_size = Some(v);
                }
            }
            // 空串视为「撤销声明」→ 回落主题，而不是把一个解析不出来的颜色塞进 resolve_paint
            "confirm-color" => self.confirm_color = if value.is_empty() { None } else { Some(value.to_string()) },
            "cancel-color" => self.cancel_color = if value.is_empty() { None } else { Some(value.to_string()) },
            _ => crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value),
        }
    }

    /// 按 id 取内容子组件，供拖拽总线寻址 Dialog 内声明了 `draggable`/`drop-target`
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

    // ===== 浮层宿主统一钩子 =====

    fn overlay_host_state(&self) -> Option<crate::component::widget::widget_trait::OverlayHostState> {
        Some(crate::component::widget::widget_trait::OverlayHostState {
            kind: "Dialog",
            is_visible: self.is_visible,
            x: self.x,
            y: self.y,
            dragged: self.user_dragged,
        })
    }

    fn apply_overlay_host_state(&mut self, state: &crate::component::widget::widget_trait::OverlayHostState) {
        // 只有用户拖过的弹框才回注旧坐标；否则保留本次布局算出的居中坐标。
        // 否则首次定位（窗口尺寸未知）产生的旧坐标会经整树重建回注，把弹框永久钉在偏心处。
        if state.dragged {
            self.x = state.x;
            self.y = state.y;
            self.user_dragged = true;
        }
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
        // `visible` 已声明 `{{}}` 绑定的不认领——显隐归模型所有，绑定重放在回注前
        // 矫正；快照再回写会拿重建前的旧值盖掉模型刚推下来的新值（同款判据）。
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

    ///  金标·Dialog：多子**隐式竖排**时容器级 `gravity` 只能写在宿主节点上——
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

    // ==================== ：内置按钮的摆位与可配面 ====================

    /// 量宽恒返 0 的假渲染器：模拟「后端拿不到字体度量」那一档（ 点名的
    /// 正是 `get_text_width` 返回 0），用来钉住兜底必须落回旧 `+10` 而不是落回居中。
    struct ZeroMeasureRender;
    impl Render for ZeroMeasureRender {
        fn draw_shape(&mut self, _shape: Shape) {}
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, _text: &str, _font_size: f32) -> f32 {
            0.0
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

    /// **缺省档逐位等于改造前**（零回归护栏）：`bw=70` 时槽位必须还是 `-160 / -80 / -45`。
    /// 本批只该动「文字在槽里怎么摆」，一旦这里动了，12 处 `show-buttons: true` 的页面
    /// 按钮位置就跟着动 —— 那不是本项改造要的效果。
    #[test]
    fn default_button_slots_match_the_legacy_literals_bitwise() {
        assert_eq!(
            Dialog::button_slots(0.0, 0.0, 400.0, 300.0, DIALOG_BUTTON_WIDTH),
            (240.0, 255.0, 320.0, 255.0, 70.0),
            "确定 x=400-160、取消 x=400-80、y=300-45、宽 70"
        );
        // 面板不在原点时同样成立（改造前就是纯相对量）
        assert_eq!(
            Dialog::button_slots(100.0, 50.0, 400.0, 300.0, DIALOG_BUTTON_WIDTH),
            (340.0, 305.0, 420.0, 305.0, 70.0)
        );
    }

    /// 命中区跟着声明宽度走（收口两处硬编码的直接后果）。
    /// 取 `button-width: 100` 这套能同时把确定/取消的左右边界都挪开的值：
    /// `(200,270)` 改造前落在两颗按钮之外（返回 None），改造后必须是「确定」；
    /// `(300,270)` 改造前是「确定」，改造后必须是「取消」。
    #[test]
    fn hit_area_follows_the_declared_button_width() {
        let mut r = NoopRender;

        let mut d = visible_dialog();
        d.show_cancel = true;
        d.button_width = Some(100.0);
        assert_eq!(
            d.handle_mouse_click(200.0, 270.0, &mut r),
            Some(DialogResult::Confirm),
            "加宽后的确定按钮左缘外扩，(200,270) 现在该点得着"
        );

        let mut d = visible_dialog();
        d.show_cancel = true;
        d.button_width = Some(100.0);
        assert_eq!(
            d.handle_mouse_click(300.0, 270.0, &mut r),
            Some(DialogResult::Cancel),
            "两颗一起外扩，改造前属于确定的那列现在属于取消"
        );

        // 零回归：显式开启 show-cancel 后，改造前的三个命中点一个都没挪
        let mut d = visible_dialog();
        d.show_cancel = true;
        assert_eq!(d.handle_mouse_click(245.0, 270.0, &mut r), Some(DialogResult::Confirm));
        let mut d = visible_dialog();
        d.show_cancel = true;
        assert_eq!(d.handle_mouse_click(325.0, 270.0, &mut r), Some(DialogResult::Cancel));
    }

    /// 美化档缺省只留「确定」：原取消槽位不再关闭弹框，单按钮槽位命中确定。
    #[test]
    fn default_dialog_hides_cancel_button() {
        let mut r = NoopRender;
        let mut d = visible_dialog();
        assert!(!d.show_cancel, "缺省不画取消按钮");
        assert_eq!(d.button_width_px(), DIALOG_BUTTON_WIDTH, "单按钮档不改 button_width_px 口径");
        let (bx, by, bw, bh) = d.confirm_only_slot(0.0, 0.0, 400.0, 300.0);
        assert_eq!((bx, by, bw, bh), (292.0, 250.0, 88.0, 34.0));
        assert_eq!(d.handle_mouse_click(325.0, 270.0, &mut r), Some(DialogResult::Confirm));
        // 原双按钮的「取消」左缘不再单独触发 Cancel
        let mut d = visible_dialog();
        assert_eq!(d.handle_mouse_click(245.0, 270.0, &mut r), None);
        let mut d = visible_dialog();
        assert_eq!(d.handle_mouse_click(330.0, 270.0, &mut r), Some(DialogResult::Confirm));
    }

    /// 文字水平居中走量宽：`NoopRender` 量到 `chars*8`，
    /// 70 宽槽里两字 16 ⇒ 起点 `box_x + 27`（改造前是写死的 `+10`）。
    #[test]
    fn text_start_is_centered_by_measurement() {
        let x = Dialog::centered_text_x(&NoopRender, "确定", 240.0, 70.0, 14.0);
        assert_eq!(x, 267.0, "240 + (70-16)/2");
        // 三字文案同样居中（改造前一律 +10，越长越偏左）：3*8=24 ⇒ 240 + 23
        assert_eq!(Dialog::centered_text_x(&NoopRender, "知道了", 240.0, 70.0, 14.0), 263.0);
    }

    /// 兜底：量宽返 0 / 文字宽出槽位时**回落旧的 `+10`**。
    /// 两个分支都必须落回改造前，而不是落回「居中」——后者在超宽时会把起点推到槽外。
    #[test]
    fn text_falls_back_to_legacy_pad_when_measurement_is_unusable() {
        assert_eq!(
            Dialog::centered_text_x(&ZeroMeasureRender, "确定", 240.0, 70.0, 14.0),
            250.0,
            "量宽返回 0 ⇒ 回落 +10"
        );
        assert_eq!(
            Dialog::centered_text_x(&NoopRender, "这是一段很长的按钮文案", 240.0, 70.0, 14.0),
            250.0,
            "文字宽（11*8=88）超出槽宽 ⇒ 回落 +10，不能把起点推到按钮外"
        );
        assert_eq!(
            Dialog::centered_text_x(&NoopRender, "确", 240.0, 70.0, 14.0),
            271.0,
            "正常量到宽度（8）时仍居中：240 + (70-8)/2"
        );
    }

    /// 纵向同理（ 后半句）：`Text` 的 y 是文字顶部，14 号字在 30 槽里
    /// 居中是 `+8`，改造前写死的 `+7` 就是那 1px 偏上。改字号时居中跟着走，不会掉出按钮。
    #[test]
    fn text_is_vertically_centered_in_the_slot() {
        assert_eq!(Dialog::centered_text_y(255.0, 14.0), 263.0, "255 + (30-14)/2");
        assert_eq!(Dialog::centered_text_y(255.0, 20.0), 260.0, "20 号字 ⇒ 255 + 5");
    }

    /// 面板过窄时收缩按钮而不是让它溢出左缘（改造前 `确定` 会画到面板外）。
    /// 收缩只发生在 `width < 2*70+20` 的极端档，正常对话框碰不到 ⇒ 缺省档断言在上面那条里。
    #[test]
    fn narrow_panel_shrinks_the_buttons_instead_of_spilling_left() {
        let (confirm_x, _, cancel_x, _, bw) = Dialog::button_slots(0.0, 0.0, 120.0, 300.0, DIALOG_BUTTON_WIDTH);
        assert_eq!((confirm_x, cancel_x, bw), (0.0, 60.0, 50.0), "(120-10-10)/2=50 ⇒ 两颗刚好塞进面板");
        assert!(confirm_x >= 0.0, "确定按钮不得越出面板左缘");
        // 误写的极小宽度被下限钳住（点不着的按钮比挤一点更糟）
        let (_, _, _, _, bw) = Dialog::button_slots(0.0, 0.0, 400.0, 300.0, 1.0);
        assert_eq!(bw, DIALOG_BUTTON_MIN_WIDTH);
    }

    /// `set_attr` 只加新臂，未识别项仍回落 `widget_common_attr`（几何兜底不能被遮蔽）。
    /// 同时钉住缺省值：不写这些属性时必须逐字等于改造前（文案「确定/取消」、宽度 70、字号 14）。
    #[test]
    fn set_attr_routes_the_button_channel_without_shadowing_geometry() {
        let mut d = visible_dialog();
        assert_eq!(d.confirm_text, "确定", "缺省文案不得变（12 处 show-buttons 页面的观感基线）");
        assert_eq!(d.cancel_text, "取消");
        assert_eq!(d.button_width_px(), DIALOG_BUTTON_WIDTH, "未声明宽度时取 70");
        assert_eq!(d.button_font_px(), DIALOG_BUTTON_FONT_SIZE);
        assert!(d.confirm_color.is_none() && d.cancel_color.is_none(), "未声明底色 ⇒ 走主题");

        Widget::set_attr(&mut d, "confirm-text", "删除");
        assert_eq!(d.confirm_text, "删除");
        Widget::set_attr(&mut d, "cancel-text", "关闭");
        assert_eq!(d.cancel_text, "关闭");
        Widget::set_attr(&mut d, "button-width", "96");
        assert_eq!(d.button_width_px(), 96.0);
        Widget::set_attr(&mut d, "button-font-size", "13");
        assert_eq!(d.button_font_px(), 13.0);
        Widget::set_attr(&mut d, "confirm-color", "#F56C6C");
        assert_eq!(d.confirm_color.as_deref(), Some("#F56C6C"));
        Widget::set_attr(&mut d, "confirm-color", "");
        assert_eq!(d.confirm_color, None, "空串视为撤销声明 ⇒ 回落主题，而不是塞个解析不出的色值");
        // 未识别项交公共兜底：width 仍能改几何
        Widget::set_attr(&mut d, "width", "320");
        assert_eq!(Widget::get_size(&d).0, 320.0, "几何兜底不得被本 override 遮蔽");
    }

    // ==================== ：浮层宿主必须真的注入继承底色 ====================

    /// `BgSource` 只派生 `Clone, Copy`（无 `PartialEq`/`Debug`）⇒ 折成可比较元组。
    /// kind 口径与 `widget_factory::button_inherited_bg_tests` 逐字一致（`3`=ThemeDialogBg）。
    fn content_label_bg(dlg: &Dialog, id: u64) -> (i32, u8, u8, u8, u8) {
        use crate::component::widget::label::{BgSource, Label};
        let w = dlg.find_widget_by_id(id).expect("内容 Label 应已建件");
        let g = w.lock().unwrap();
        let l = g.as_any().downcast_ref::<Label>().expect("应为 Label");
        match l.inherited_bg {
            Some(BgSource::Explicit(c)) => (0, c.red, c.green, c.blue, c.alpha),
            Some(BgSource::ThemeSurface) => (1, 0, 0, 0, 0),
            Some(BgSource::ThemeBackground) => (2, 0, 0, 0, 0),
            Some(BgSource::ThemeDialogBg) => (3, 0, 0, 0, 0),
            None => (-1, 0, 0, 0, 0),
        }
    }

    /// 的原样形状：`Dialog { background-color: #f5f7fa } Label` 走**真实建件路径**
    /// 后，那颗 Label 的继承字段必须是 Explicit(245,247,250)。
    ///
    /// 本缺口属「注入逻辑写了但从不被调用」：控件级单测（`label.rs`）只能证明「拿到值就会铺」，
    /// 证不了「拿得到值」，所以必须跑完整 `build_content_children → emit_* → create_and_push`。
    /// 框架在  给 CheckBox/Button 定的就是这条门禁（本缺口是同一形状的第二例）。
    #[test]
    fn content_label_receives_the_inherited_bg() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn label(id: u64) -> Component {
            let mut c = Component::new("Label".to_string());
            c.id = id;
            c.attributes.insert("height".to_string(), px(20.0));
            c
        }
        fn solid(v: &str) -> AttrValue {
            AttrValue::Color(v.to_string())
        }

        // ① 宿主显式纯色 ⇒ seed 取宿主自身底色，子件拿到那个字面色
        let mut host = Component::new("Dialog".to_string());
        host.attributes.insert("background-color".to_string(), solid("#f5f7fa"));
        host.children.push(label(801));
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);
        assert_eq!(
            content_label_bg(&d, 801),
            (0, 0xf5, 0xf7, 0xfa, 255),
            "灰底弹窗里的 Label 必须继承到宿主底色，而不是停在 None（None ⇒ 退回白底）"
        );

        // ② 宿主未声明底色 ⇒ 落 ThemeDialogBg，即面板本体那笔 `unwrap_or(dialog_bg_color)`。
        // 钉住「传枚举变体而不是烘死色值」⇒ 运行期换主题仍跟得上。
        let mut bare = Component::new("Dialog".to_string());
        bare.children.push(label(802));
        let mut d2 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d2.build_content_children(&bare, 20.0, 46.0, 360.0, 200.0);
        assert_eq!(content_label_bg(&d2, 802), (3, 0, 0, 0, 0), "无底弹窗里的 Label 应按主题浮层底色播种");

        // ③ 嵌套一层自带底色的容器 ⇒ 最近祖先优先，seed 不得反过来覆盖子容器纯色
        let mut bar = Component::new("VLayout".to_string());
        bar.id = 803;
        bar.attributes.insert("background-color".to_string(), solid("#ffffff"));
        bar.children.push(label(804));
        let mut nested = Component::new("Dialog".to_string());
        nested.attributes.insert("background-color".to_string(), solid("#f5f7fa"));
        nested.children.push(bar);
        let mut d3 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d3.build_content_children(&nested, 20.0, 46.0, 360.0, 200.0);
        assert_eq!(content_label_bg(&d3, 804), (0, 255, 255, 255, 255), "白底条里的 Label 应取最近的白色而不是弹窗灰");

        // ④ 零回归：Label 自己声明了底色时不得被注入改写（三级兜底第一级仍最优先）
        let mut own = label(805);
        own.attributes.insert("background-color".to_string(), solid("#ff0000"));
        let mut explicit = Component::new("Dialog".to_string());
        explicit.attributes.insert("background-color".to_string(), solid("#f5f7fa"));
        explicit.children.push(own);
        let mut d4 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d4.build_content_children(&explicit, 20.0, 46.0, 360.0, 200.0);
        assert_eq!(content_label_bg(&d4, 805), (-1, 0, 0, 0, 0), "显式底色的 Label 不该被注入覆盖（保持 None 即可）");
    }

    // ==================== ：遮罩判定与绘制同源 + 关闭来源可诊断 ====================

    ///   的核心形状：绘制快照与 live 几何分叉后，**点在画出来的面板内绝不误关**。
    /// 建帧（Overlay 登记）之后程序化把面板挪走（`set_position`，不重登记 Overlay）——
    /// 改造前这一下点击（画在旧面板内、live 矩形外）会被当成点遮罩、整框消失丢输入；
    /// 现在两份矩形任一份说「点在框里」就保持打开。
    #[test]
    fn mask_click_inside_drawn_panel_never_closes_after_geometry_fork() {
        let mut r = NoopRender;
        let mut d = visible_dialog(); // 400×300 @ (0,0)
        // 建帧：登记绘制快照 (0,0,400,300)（模拟 Overlay 已经按这份矩形画了一帧）
        let _entry = d.create_overlay_entry(1, 800.0, 600.0);
        // live 面板挪到 (50,50)：画面仍停在旧快照上
        Widget::set_position(&mut d, 50.0, 50.0);
        // 点在画出来的面板内（旧面板左缘内侧）、live 矩形之外 —— 改造前在这里整框消失
        assert!(
            d.handle_mouse_click(20.0, 150.0, &mut r).is_none(),
            "点落在绘制侧面板内不得被当成遮罩点击关闭"
        );
        assert!(d.is_visible, "误关会造成半张表单丢失，分叉时宁可保持打开");
        // 点在两份矩形之外（live 面板右侧外）：真遮罩，照常关闭
        assert_eq!(
            d.handle_mouse_click(470.0, 150.0, &mut r),
            Some(DialogResult::Close),
            "两份矩形之外的点击仍是合法遮罩关闭"
        );
        assert!(!d.is_visible);
    }

    ///  关闭来源随路径落位——× 是 `"x"`、遮罩是 `"mask"`、程序 `hide()` 是 `"program"`，
    /// `show()` 重开时清零（上一轮来源不带入本轮）。`@close` 的 value 即 `close_event_value()`。
    #[test]
    fn close_reason_reflects_the_actual_close_path() {
        let mut r = NoopRender;
        // × 路径
        let mut d = visible_dialog();
        let (cx, cy) = close_hit();
        let _ = d.handle_mouse_click(cx, cy, &mut r);
        assert_eq!(d.close_reason, "x", "× 关闭的来源应是 x");
        assert_eq!(d.close_event_value(), "x");
        // 遮罩路径
        let mut d = visible_dialog();
        let _ = d.handle_mouse_click(-10.0, 150.0, &mut r);
        assert_eq!(d.close_reason, "mask", "点遮罩关闭的来源应是 mask");
        assert_eq!(d.close_event_value(), "mask");
        // 程序侧 hide()
        let mut d = visible_dialog();
        d.hide();
        assert_eq!(d.close_reason, "program", "程序侧 hide 的来源应是 program");
        // show() 重开清零
        d.show();
        assert_eq!(d.close_reason, "", "重开后上一轮来源必须清零");
        assert_eq!(d.close_event_value(), "close", "空缺时 @close value 回落 close");
        // 重开后来源重新可写（先遮罩关一次再验证不被上一轮污染）
        let _ = d.handle_mouse_click(-10.0, 150.0, &mut r);
        assert_eq!(d.close_reason, "mask");
    }

    ///   的零回归护栏：从未建帧（drawn_rect 缺省）时遮罩判定回落旧行为——
    /// 纯程序态（没有 Overlay 画面）点 live 矩形外就是遮罩点击。
    #[test]
    fn mask_outside_still_closes_without_a_registered_overlay_frame() {
        let mut r = NoopRender;
        let mut d = visible_dialog();
        assert!(
            d.drawn_rect.get().is_none(),
            "未建帧前绘制快照必须缺省（回落旧行为的前提）"
        );
        assert_eq!(
            d.handle_mouse_click(-10.0, 150.0, &mut r),
            Some(DialogResult::Close),
            "未建帧时点 live 矩形外照常关闭（旧行为不变）"
        );
    }

    ///  `set_position` 程序化移动后内容子件绝对坐标随之重排
    /// （拖拽链早已同步；这里钉住程序化路径不再留下「子件停在旧位置」的错位）。
    #[test]
    fn set_position_repositions_content_children() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        let mut label = Component::new("Label".to_string());
        label.id = 901;
        label.attributes.insert("width".to_string(), px(100.0));
        label.attributes.insert("height".to_string(), px(20.0));

        let mut host = Component::new("Dialog".to_string());
        host.children.push(label);
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);
        d.show();
        assert_eq!(d.find_widget_by_id(901).unwrap().lock().unwrap().get_position().0, 20.0);
        // 程序化挪动宿主：子件 x 必须跟着 +30
        Widget::set_position(&mut d, 30.0, 0.0);
        assert_eq!(
            d.find_widget_by_id(901).unwrap().lock().unwrap().get_position().0,
            50.0,
            "set_position 后子件绝对坐标必须随宿主平移"
        );
    }

    /// ecg-mis「VIP 查看密码」框复现（2026-11-25 用户报障）：
    /// ① 多行说明 Label（`width: match_parent` + `height: wrap_content` + `multiline: true`）
    ///    在 emit_vertical 里经 `size_or` → `wrap_size`（**无宽度上下文**）测量，回退单行高，
    ///    说明文字按真实宽度软换行后溢出盒外、压到 Input 上（截图现象）；
    /// ② 点输入框后直接在 Dialog 上打字，字符应进入 Input（`focused_child` 链路）。
    #[test]
    fn vip_pwd_dialog_multiline_hint_and_input_typing() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        // 说明行：绑定烘回后的 String 形态（与 case_manage.ui 的 vip_pwd_dialog 内容一致）
        let mut hint = Component::new("Label".to_string());
        hint.id = 701;
        hint.attributes.insert("text".to_string(), AttrValue::String(
            "这一例还没有查看密码（D20 之前标的 VIP 与演示数据都没存下密码）。设一个之后：\n你（设置人）可直接查看它的完整内容；其他账号在列表里只看到科室和病历号，其余都是 ***，必须输入此密码才能解锁查看。密码至少 4 位，请牢记；忘记只能取消 VIP 后重新设置。".to_string()));
        hint.attributes.insert("width".to_string(), AttrValue::MatchParent);
        hint.attributes.insert("height".to_string(), AttrValue::WrapContent);
        hint.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        hint.attributes.insert("font-size".to_string(), px(12.0));

        let mut input = Component::new("Input".to_string());
        input.id = 702;
        input.attributes.insert("placeholder".to_string(), AttrValue::String("请输入 VIP 查看密码".to_string()));
        input.attributes.insert("password".to_string(), AttrValue::Bool(true));
        input.attributes.insert("width".to_string(), AttrValue::MatchParent);
        input.attributes.insert("height".to_string(), px(34.0));

        let mut err = Component::new("Label".to_string());
        err.id = 703;
        err.attributes.insert("text".to_string(), AttrValue::String(String::new()));
        err.attributes.insert("width".to_string(), AttrValue::MatchParent);
        err.attributes.insert("height".to_string(), AttrValue::WrapContent);
        err.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        err.attributes.insert("font-size".to_string(), px(12.0));

        let mut v = Component::new("VLayout".to_string());
        v.id = 900;
        v.attributes.insert("space".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-bottom".to_string(), px(4.0));
        v.children.push(hint);
        v.children.push(input);
        v.children.push(err);

        let mut d = Dialog::new(0.0, 0.0, 460.0, 250.0, "VIP 查看密码");
        d.show();
        let mut host = Component::new("Dialog".to_string());
        host.children.push(v);
        d.build_content_children(&host, 0.0, 40.0, 460.0, 160.0);

        let rect = |d: &Dialog, id: u64| {
            let w = d.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        let (hx, hy, hw, hh) = rect(&d, 701);
        let (_, iy, _, ih) = rect(&d, 702);
        // ① 说明行必须按多行计高（估侧 ≥2 行 = 2×(12+4)），且矩形不得压到 Input
        assert!(hh >= 32.0, "多行说明行 wrap_content 高度应≥2 行，实得 {}", hh);
        assert!(
            hy + hh <= iy + 0.5,
            "说明行矩形不得压到输入框：label bottom {} vs input top {}",
            hy + hh, iy
        );
        // ② 点输入框中心并打字
        let mut r = NoopRender;
        let cx = hx + hw / 2.0;
        let cy = iy + ih / 2.0;
        assert!(
            d.handle_mouse_click(cx, cy, &mut r).is_none(),
            "点输入框不应关闭对话框"
        );
        d.handle_char_input('a');
        let w = d.find_widget_by_id(702).expect("输入框应已建件");
        let w = w.lock().unwrap();
        let input = w.as_any().downcast_ref::<crate::component::widget::input::Input>()
            .expect("702 应为 Input");
        assert_eq!(input.text, "a", "点击输入框后打字应进入 Input");
    }

    /// ecg-mis VIP 密码框的**真实链路**复现：绑定文本（`{{vip_pwd_hint}}`）建件期为空、
    /// 开框后才经 `set_inner_widget_attr` 推入。推入后必须重排：说明行盒高按行数扩展、
    /// 输入框等兄弟整体下移，说明行矩形不得压到输入框；点输入框打字仍要能进字。
    #[test]
    fn vip_pwd_dialog_bound_hint_reflows_after_push() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        const HINT: &str = "这一例还没有查看密码（D20 之前标的 VIP 与演示数据都没存下密码）。设一个之后：\n你（设置人）可直接查看它的完整内容；其他账号在列表里只看到科室和病历号，其余都是 ***，必须输入此密码才能解锁查看。密码至少 4 位，请牢记；忘记只能取消 VIP 后重新设置。";

        // 建件期：text 还是绑定（此处以空 String 形态等价建件，与「拿不到真实文本」一致）
        let mut hint = Component::new("Label".to_string());
        hint.id = 711;
        hint.attributes.insert("text".to_string(), AttrValue::String(String::new()));
        hint.attributes.insert("width".to_string(), AttrValue::MatchParent);
        hint.attributes.insert("height".to_string(), AttrValue::WrapContent);
        hint.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        hint.attributes.insert("font-size".to_string(), px(12.0));

        let mut input = Component::new("Input".to_string());
        input.id = 712;
        input.attributes.insert("password".to_string(), AttrValue::Bool(true));
        input.attributes.insert("width".to_string(), AttrValue::MatchParent);
        input.attributes.insert("height".to_string(), px(34.0));

        let mut err = Component::new("Label".to_string());
        err.id = 713;
        err.attributes.insert("text".to_string(), AttrValue::String(String::new()));
        err.attributes.insert("width".to_string(), AttrValue::MatchParent);
        err.attributes.insert("height".to_string(), AttrValue::WrapContent);
        err.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        err.attributes.insert("font-size".to_string(), px(12.0));

        let mut v = Component::new("VLayout".to_string());
        v.id = 901;
        v.attributes.insert("space".to_string(), px(10.0));
        v.children.push(hint);
        v.children.push(input);
        v.children.push(err);

        let mut d = Dialog::new(0.0, 0.0, 460.0, 250.0, "VIP 查看密码");
        d.show();
        let mut host = Component::new("Dialog".to_string());
        host.children.push(v);
        d.build_content_children(&host, 20.0, 40.0, 420.0, 165.0);

        let rect = |d: &Dialog, id: u64| {
            let w = d.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        // 建件期（文本为空）：说明行就是单行
        let (_, hy0, _, hh0) = rect(&d, 711);
        assert!(hh0 < 32.0, "空文本建件期应为单行盒高，实得 {}", hh0);

        // 开框前后推入说明文本 → 必须重排
        assert!(d.set_inner_widget_attr(711, "text", HINT), "绑定推入应命中内容子件");
        let (hx, hy, hw, hh) = rect(&d, 711);
        assert!(hh > hh0 + 15.0, "推入说明文本后盒高应扩展为多行：{} → {}", hh0, hh);
        let (_, iy, _, ih) = rect(&d, 712);
        assert!(
            hy + hh <= iy + 0.5,
            "说明行矩形不得压到输入框：label bottom {} vs input top {}",
            hy + hh, iy
        );
        // 输入框必须被推到说明行之下（而不是留在建件期的旧位置）
        assert!(iy >= hy0 + hh0 + 10.0, "输入框应随说明行增高整体下移");

        // 点输入框中心 + 打字
        let mut r = NoopRender;
        let cx = hx + hw / 2.0;
        let cy = iy + ih / 2.0;
        assert!(d.handle_mouse_click(cx, cy, &mut r).is_none(), "点输入框不应关闭对话框");
        d.handle_char_input('x');
        d.handle_char_input('y');
        let w = d.find_widget_by_id(712).expect("输入框应已建件");
        let w = w.lock().unwrap();
        let input = w.as_any().downcast_ref::<crate::component::widget::input::Input>()
            .expect("712 应为 Input");
        assert_eq!(input.text, "xy", "重排后点输入框打字应进入 Input");

        // 错误红字推入（确认失败场景）：错误行在其后、无后续兄弟，不越界即可
        assert!(d.set_inner_widget_attr(713, "text", "VIP 查看密码至少 4 位"));
        let (_, ey, _, eh) = rect(&d, 713);
        assert!(eh >= 16.0, "错误行推入后盒高应≥1 行，实得 {}", eh);
        assert!(ey >= iy + ih, "错误行应在输入框之下");
    }

    /// 模拟 `#[derive(FieldAccessor)]` 生成物的树节点（手写 FieldGettable + 注册转换器，
    /// 与宏 ctor 注册的四个函数逐一等价——否则 `set_data_any` 的 Any→TreeItemData 转换
    /// 会退化为「无 children、无字段读取」的空壳行）。
    #[derive(Clone, Debug, Default)]
    struct DialogTestNode {
        id: String,
        name: String,
        children: Vec<DialogTestNode>,
    }

    impl DialogTestNode {
        fn leaf(id: &str) -> Self {
            Self { id: id.to_string(), name: id.to_string(), children: Vec::new() }
        }
        fn group(id: &str, children: Vec<DialogTestNode>) -> Self {
            Self { id: format!("grp:{id}"), name: id.to_string(), children }
        }
    }

    impl crate::component::widget::list::FieldGettable for DialogTestNode {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            match name {
                "id" => Some(huiyu_gui_common::Value::String(self.id.clone())),
                "name" => Some(huiyu_gui_common::Value::String(self.name.clone())),
                _ => None,
            }
        }
        fn get_field_any(&self, name: &str) -> Option<Box<dyn std::any::Any + Send + Sync>> {
            match name {
                "children" => Some(Box::new(self.children.clone())),
                _ => None,
            }
        }
    }

    /// **复现「管理科室树空白」的完整链路**：Dialog → VLayout(weight) → Tree{data 绑定}
    /// + TreeItemLayout 行模板，数据经 `WidgetRegistry::set_tree_data_any`（sync_view_data
    ///   的同一条出口）回灌。三件事必须同时成立：
    /// 1. Dialog 自己的纵向布局把 `height:0 + weight:1` 的树撑到实际高度（撑不到＝权重缺口）；
    /// 2. `set_tree_data_any` 按数值 id 下钻 Dialog 命中树（命中不了＝回灌静默丢失）；
    /// 3. 转换器注册后子树递归成真节点、勾选联动可用（缺了＝整树退化成空壳行）。
    #[test]
    fn dialog_inner_tree_weight_layout_and_data_any_push() {
        use crate::component::widget::tree::{register_tree_item_converter, Tree};

        // 注册转换器 + key/display/字段读取器（等价 FieldAccessor ctor 的完整注册）
        register_tree_item_converter::<DialogTestNode>(|any| {
            any.downcast::<DialogTestNode>().ok().map(|c| Box::new(*c) as Box<dyn crate::component::widget::tree::TreeItemData>)
        });
        crate::component::widget::tree::register_tree_item_field_readers::<DialogTestNode>(
            |any| any.downcast_ref::<DialogTestNode>().map(|n| n.id.clone()),
            |any| any.downcast_ref::<DialogTestNode>().map(|n| n.name.clone()),
        );
        crate::component::widget::tree::register_tree_item_field_getter::<DialogTestNode>(|any, field| {
            any.downcast_ref::<DialogTestNode>().and_then(|n| match field {
                "id" => Some(n.id.clone()),
                "name" => Some(n.name.clone()),
                _ => None,
            })
        });
        crate::component::widget::tree::register_tree_item_clone_fn::<DialogTestNode>();

        // 组件树：Tree 带行模板（与 user_manage.ui 的 dept_tree 逐字同构的关键属性）
        let mut label_c = Component::new("Label".to_string());
        label_c.id = 810;
        label_c.attributes.insert("text".to_string(), AttrValue::String("标题".to_string()));
        label_c.attributes.insert("width".to_string(), AttrValue::MatchParent);
        label_c.attributes.insert("height".to_string(), AttrValue::WrapContent);

        let mut row_lbl = Component::new("Label".to_string());
        row_lbl.id = 812;
        row_lbl.attributes.insert("text".to_string(), AttrValue::String("{{name}}".to_string()));
        row_lbl.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row_lbl.attributes.insert("height".to_string(), AttrValue::Number(34.0, Some("px".to_string())));

        let mut row_h = Component::new("HLayout".to_string());
        row_h.id = 811;
        row_h.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row_h.attributes.insert("height".to_string(), AttrValue::Number(34.0, Some("px".to_string())));
        row_h.children.push(row_lbl);

        let mut tpl = Component::new("TreeItemLayout".to_string());
        tpl.id = 811;
        tpl.children.push(row_h);

        let mut tree_c = Component::new("Tree".to_string());
        tree_c.id = 800;
        tree_c.attributes.insert("width".to_string(), AttrValue::MatchParent);
        tree_c.attributes.insert("height".to_string(), AttrValue::Number(0.0, Some("px".to_string())));
        tree_c.attributes.insert("weight".to_string(), AttrValue::Weight(1));
        tree_c.attributes.insert("data".to_string(), AttrValue::Interpolation("dept_tree_rows".to_string()));
        tree_c.attributes.insert("checkable".to_string(), AttrValue::Bool(true));
        tree_c.attributes.insert("row-height".to_string(), AttrValue::Number(34.0, Some("px".to_string())));
        tree_c.children.push(tpl);

        let mut v = Component::new("VLayout".to_string());
        v.id = 801;
        v.attributes.insert("width".to_string(), AttrValue::MatchParent);
        v.attributes.insert("height".to_string(), AttrValue::MatchParent);
        v.children.push(label_c);
        v.children.push(tree_c);

        let mut dlg_c = Component::new("Dialog".to_string());
        dlg_c.id = 802;
        dlg_c.children.push(v);

        let mut d = Dialog::new(0.0, 0.0, 700.0, 660.0, "管理科室");
        d.show();
        d.build_content_children(&dlg_c, 20.0, 40.0, 660.0, 580.0);

        // ⓪ 建件期 DSL 默认值：与真实 dept_tree 相同——`default-expand-level: 2` 在建件期
        //    经 set_attr 立即重放（此时树还是空的，只记参数）。
        {
            let tree_ptr = d.find_widget_by_id(800).expect("Tree 内容子件应已建件");
            let mut w = tree_ptr.lock().unwrap();
            w.as_any_mut().downcast_mut::<Tree>().expect("800 应为 Tree").set_attr("default-expand-level", "2");
        }

        // ① 权重布局：树必须拿到「总高 − 标题行」的实际高度，而不是停在 0
        let tree_ptr = d.find_widget_by_id(800).expect("Tree 内容子件应已建件");
        let (_, _, tw, th) = {
            let w = tree_ptr.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        assert!(th > 100.0, "height:0 + weight:1 的树在 Dialog 内应被撑到实际高度，实得 {th}");
        assert!(tw > 100.0, "树宽应 match_parent，实得 {tw}");

        // ② 数据回灌：走 WidgetRegistry::set_tree_data_any（与 sync_view_data 同一条出口）
        let mut reg = crate::component::widget::widget_trait::WidgetRegistry::new();
        let dlg_ptr: crate::component::widget::widget_trait::WidgetPtr =
            std::sync::Arc::new(std::sync::Mutex::new(Box::new(d) as Box<dyn crate::component::widget::widget_trait::Widget>));
        reg.insert(700, dlg_ptr);

        let hospital = DialogTestNode::group("医院", vec![
            DialogTestNode::group("院区", vec![DialogTestNode::leaf("心内科"), DialogTestNode::leaf("呼吸科")]),
        ]);
        let items: Vec<Box<dyn std::any::Any + Send + Sync>> = vec![Box::new(hospital)];
        assert!(
            reg.set_tree_data_any(800, items),
            "set_tree_data_any 必须下钻 Dialog 命中树（返回 false ⇒ 回灌静默丢失）"
        );

        // ③ 树内容：根 1 个、其下嵌套完整（转换器生效），勾选联动可用
        let tree_ptr = reg.get(700).unwrap();
        let found = tree_ptr.lock().unwrap().inner_widget_by_numeric_id(800);
        let tree_ptr = found.expect("Dialog 顶层件应能按数值 id 找到树");
        let mut w = tree_ptr.lock().unwrap();
        let tree = w.as_any_mut().downcast_mut::<Tree>().expect("800 应为 Tree");
        assert_eq!(tree.root_count(), 1);
        assert!(tree.visible_row_count() >= 2, "数据就位后可见行数应≥2（医院/院区：expand-level=2 只展开根层），实得 {}", tree.visible_row_count());

        // ④ 真实 .ui 的属性全序列逐个重放（dept_tree 的 DSL 属性表，除 expand-level 已在
        //    建件期设过）——每步后都查可见行数，哪一步把可见行数打到 0，哪一步就是「树空白」元凶。
        let spec = "心内科,呼吸科";
        let replay: [(&str, &str); 6] = [
            ("row-height", "34"),
            ("indent-width", "16"),
            ("checkable", "true"),
            ("searchable", "true"),
            ("search-match-key", "false"),
            ("filter-text", ""),
        ];
        for (name, value) in replay {
            tree.set_attr(name, value);
            assert!(
                tree.visible_row_count() >= 2,
                "set_attr(\"{name}\", \"{value}\") 后可见行数归零——树空白元凶"
            );
        }
        tree.set_attr("reapply-defaults", "true");
        tree.set_attr("default-checked", spec);
        assert!(tree.visible_row_count() >= 2, "default-checked 重放后可见行数归零");

        // 勾选容器 = 全选其下叶子（与业务侧「勾医院全选科室」一致）
        tree.set_default_checked("grp:医院");
        let keys = tree.get_checked_keys();
        assert!(keys.contains(&"心内科".to_string()) && keys.contains(&"呼吸科".to_string()), "容器勾选应传播到叶子，实得 {keys:?}");
    }

    /// 0.1.16：Dialog 内容区 HLayout 内的 VLayout 卡片若声明了 border-color {{}} 绑定，
    /// 容器自身必须建件并登记为 DialogChild，否则选中边框在运行期永远 MISS。
    #[test]
    fn nested_layout_container_border_binding_reaches_dialog_child() {
        let mut card = Component::new("VLayout".to_string());
        card.id = 9003;
        card.attributes.insert("width".to_string(), AttrValue::String("200px".to_string()));
        card.attributes.insert("height".to_string(), AttrValue::String("74px".to_string()));
        card.attributes.insert("border-width".to_string(), AttrValue::String("2px".to_string()));
        card.attributes.insert(
            "border-color".to_string(),
            AttrValue::Interpolation("skin_dark_border".to_string()),
        );
        let mut label = Component::new("Label".to_string());
        label.id = 9004;
        label.attributes.insert("text".to_string(), AttrValue::String("深色".to_string()));
        card.children.push(label);

        let mut row = Component::new("HLayout".to_string());
        row.id = 9002;
        row.children.push(card);

        let mut host = Component::new("VLayout".to_string());
        host.id = 9001;
        host.children.push(row);

        let mut dlg = Dialog::new(0.0, 0.0, 500.0, 300.0, "换肤");
        dlg.build_content_children(&host, 0.0, 0.0, 500.0, 300.0);
        assert!(
            dlg.content_children.iter().any(|dc| dc.id == 9003),
            "带外观绑定的嵌套 VLayout 应登记为 DialogChild"
        );
        assert!(
            dlg.set_inner_widget_attr(9003, "border-color", "#20808D"),
            "嵌套 VLayout 的 border-color 绑定必须命中"
        );
        let style = dlg.content_children.iter()
            .find(|dc| dc.id == 9003)
            .and_then(|dc| dc.widget.lock().ok())
            .and_then(|w| w.as_any().downcast_ref::<crate::component::widget::layout::Layout>()
                .and_then(|l| l.border_color.clone()));
        assert_eq!(style, Some(ColorStyle::Color(Color::rgb(0x20, 0x80, 0x8D))));
    }

    /// 内容区非 Button 子件（HLayout / Label / Image）声明 `@click` 时同样派发 Click，
    /// 未声明者仍吞掉点击不关闭模态框。
    #[test]
    fn content_layout_click_handler_dispatches_click() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        let mut row = Component::new("HLayout".to_string());
        row.id = 921;
        row.attributes.insert("height".to_string(), px(36.0));
        row.attributes.insert(
            "background-color".to_string(),
            AttrValue::String("transparent".to_string()),
        );
        row.attributes.insert(
            "@click".to_string(),
            AttrValue::String("on_pick_sqlite".to_string()),
        );
        let mut label = Component::new("Label".to_string());
        label.id = 922;
        label.attributes.insert("width".to_string(), px(60.0));
        label.attributes.insert("height".to_string(), px(20.0));
        row.children.push(label);

        let mut plain = Component::new("HLayout".to_string());
        plain.id = 923;
        plain.attributes.insert("height".to_string(), px(36.0));

        let mut host = Component::new("Dialog".to_string());
        host.children.push(row);
        host.children.push(plain);

        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.is_visible = true;
        d.is_modal = true;
        d.build_content_children(&host, 20.0, 46.0, 360.0, 120.0);
        let mut r = NoopRender;

        assert!(d.handle_mouse_click(60.0, 80.0, &mut r).is_none());
        let events = d.take_pending_events();
        assert!(
            events.iter().any(|e| e.event_type == EventType::Click
                && e.value.as_ref().and_then(|v| v.as_str()) == Some("on_pick_sqlite")),
            "HLayout 声明的 @click 应派发 Click(handler)"
        );
        assert!(d.is_visible, "命中内容行不应关闭模态框");

        assert!(d.handle_mouse_click(60.0, 130.0, &mut r).is_none());
        assert!(d.take_pending_events().is_empty(), "未声明 @click 的内容行不应产生事件");
        assert!(d.is_visible, "未声明 @click 的内容行仍应吞掉点击防误关");
    }

    /// 同一个 Dialog 复用时，显式显示入口（registry 调用 `rebuild_content()` + `show()`）
    /// 必须按最新模板重建内容子件：标题、提示与表单行数都随本轮模型变化，不得残留上一轮的输入/列集。
    /// 同时校验：① 仅 `show()` 不重建（整树重建恢复可见宿主时须保住刚重放的绑定值）；
    /// ② 运行期 `height` 变更后内容区按当前面板高度重算。
    #[test]
    fn show_rebuilds_content_children_from_latest_template() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn label(id: u64, text: &str) -> Component {
            let mut c = Component::new("Label".to_string());
            c.id = id;
            c.attributes.insert("height".to_string(), px(30.0));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        }
        let label_text = |d: &Dialog, id: u64| -> Option<String> {
            let w = d.find_widget_by_id(id)?;
            let w = w.lock().unwrap();
            w.as_any().downcast_ref::<crate::component::widget::label::Label>()
                .map(|l| l.text.clone())
        };

        let mut d = Dialog::new(0.0, 0.0, 400.0, 420.0, "行数据编辑");
        let first = d.content_area_rect();
        let mut host = Component::new("Dialog".to_string());
        host.children.push(label(931, "新增行 · devices"));
        host.children.push(label(932, "留空表示使用列默认值"));
        d.build_content_children(&host, first.0, first.1, first.2, first.3);
        d.show();
        assert_eq!(label_text(&d, 931).as_deref(), Some("新增行 · devices"));
        assert_eq!(d.content_children.len(), 2);
        // 模拟上一轮残留的输入焦点与未消费事件，重开时须清零
        d.focused_child = Some(d.content_children[0].widget.clone());
        d.pending_events.push(Event::new(EventType::Input, 931));
        d.hide();

        // 应用侧把标题/提示/列集改为编辑态（少一列主键），并调小 dialog 高度
        d.set_size(400.0, 340.0);
        let mut host2 = Component::new("Dialog".to_string());
        host2.children.push(label(931, "编辑行 · devices 第 1 行"));
        host2.children.push(label(932, "仅提交修改过的列"));
        host2.children.push(label(933, "name"));
        d.build_content_children(&host2, first.0, first.1, first.2, first.3);
        // 模拟整树重建后的绑定重放：推入当前模型文本，再调 show() 恢复可见宿主
        d.set_inner_widget_attr(931, "text", "编辑行 · devices 第 1 行");
        d.show();
        assert_eq!(label_text(&d, 931).as_deref(), Some("编辑行 · devices 第 1 行"),
            "仅 show() 不得重建，否则整树重建重放的绑定会被清回 DSL 初值");

        // 模拟显式打开（新增→取消→编辑）：按最新模板重建 + show()
        d.rebuild_content();
        d.show();
        assert_eq!(label_text(&d, 931).as_deref(), Some("编辑行 · devices 第 1 行"));
        assert_eq!(label_text(&d, 932).as_deref(), Some("仅提交修改过的列"));
        assert_eq!(d.content_children.len(), 3, "表单行数应随最新模板变化，不残留上一轮列集");
        assert!(d.focused_child.is_none(), "重开时须清除旧输入焦点");
        assert!(d.take_pending_events().is_empty(), "重开时须丢弃上一轮未消费事件");
        let expect_h = (340.0 - d.title_bar_height - d.button_area_height).max(0.0);
        assert!((d.content_rect.3 - expect_h).abs() < 0.5, "内容区高度应跟随当前面板高度");
    }
}
