//!  组件元数据注册表（catalog）。
//!
//! 供设计器（工具箱 + 属性面板）从**组件体系自身派生**元数据，组件/属性/事件扩充时设计器
//! 零手工同步（一致性由本模块末尾的常驻门禁测试钉住，与本项目「文档基于源码核实」同一哲学）。
//!
//! # 权威源
//! - **可构造 tag 集 + 每 tag 属性集**：[`crate::component::widget::widget_trait::create_widget`]
//!   的 match 臂。本表的 `ATTRS` 由脚本从工厂臂逐 tag 抽取 `get_attr_*(component, "k")` /
//!   `*_attrs.get("k")` / `pseudo_color(x, "k")` 所得（551 条 / 71 tag），是工厂**实际消费**的属性名。
//! - **事件集**：`crate::event::EventType::from_str`（DSL `@event`）。门禁直接调用其校验，不复制列表。
//!
//! 派生信息（类别 / 子件性 / 值类型 / 单位）为**启发式**，仅供 B3 属性面板初分类渲染；
//! 枚举域/默认值的精修归 B3（编辑即时值时按需补充），此处不虚构。

use std::collections::HashSet;

/// 组件值类型（供属性面板选择控件）。启发式派生。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrKind {
    /// 文本（双/单引号字符串）
    ///
    /// ⚠ **引号即语义**：本类属性（`text` / `title` / `placeholder` / `content` …）要随视图
    /// 字段刷新时，DSL 侧必须写**反引号模板**（`` `共 {{n}} 条` ``）或**裸 `{{}}`**（`{{name}}`）才会
    /// 登记绑定；写成双引号（`"{{name}}"`）是**字面量**，占位符会原样画上屏（解析期会给一条
    /// 进程级去重 `warn`，口径见 `tokenizer::warn_quoted_interp` 与 `documents/zh/binding_expression.md` §1.1）。
    /// 例外：`Table` / `List` / `Tree` / `Repeater` 的**行模板**由组件自己按行数据展开 `{{}}`，那里双引号才是正确写法。
    Text,
    /// 模板串（反引号，内含 {{}}）—— 随字段刷新（与 [`Self::Text`] 的唯一差别就是引号）
    Template,
    /// 插值绑定 {{field}}（整值即一个绑定，静态文本无法混排）—— 随字段刷新
    Interp,
    /// 颜色（#rgb/#rrggbb/#rrggbbaa）
    Color,
    /// 长度（带 px/hx/dp/pt 单位）
    Length,
    /// 百分比
    Percent,
    /// 纯数值（无单位，如 value/max/min/opacity 0..1）
    Number,
    /// 布尔
    Bool,
    /// 枚举（有限取值域）
    Enum,
    /// url(...) 资源
    Url,
    /// 其它/未知（原样文本编辑）
    Other,
}

/// 组件类别（工具箱分组）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Layout,
    Container,
    Basic,
    Form,
    Data,
    Feedback,
    Navigation,
    Media,
    Animation,
    Overlay,
    Advanced,
}

/// 单个 tag 的注册项：tag + 工厂实际消费的属性名列表。
const fn pair(tag: &'static str, attrs: &'static [&'static str]) -> (&'static str, &'static [&'static str]) {
    (tag, attrs)
}

/// 全量组件-属性登记表（权威：由工厂臂抽取）。
pub const ATTRS: &[(&str, &[&str])] = &[
    pair("AnimalDialog", &["offset-x", "offset-y", "position", "title"]),
    pair("Audio", &["autoplay", "loop", "src", "volume"]),
    pair("Badge", &["background-color", "border-color", "border-width", "color", "corner", "font-size", "hidden", "is-dot", "max", "offset-x", "offset-y", "prefix", "show-zero", "suffix", "text-color", "type", "value"]),
    pair("Barcode", &["background-color", "color", "data", "font-size", "show-text", "text", "value"]),
    pair("BehaviorAnimation", &["curve", "source", "source-property", "source-range", "target", "target-property", "target-range"]),
    pair("BoxLayout", &["background", "background-color", "border-color", "border-radius", "border-width", "box-shadow"]),
    pair("Breadcrumb", &["separator"]),
    pair("Button", &["active", "active-bar-color", "active-bar-width", "active-group", "active-value", "background-color", "border-color", "border-radius", "border-width", "circle", "color", "disabled", "font-size", "h-align", "icon", "icon-height", "icon-width", "padding-bottom", "padding-left", "padding-right", "padding-top", "plain", "round", "size", "text", "type", "v-align"]),
    pair("Calendar", &["clearable", "first-day-of-week", "month", "selected-day", "year"]),
    pair("Canvas", &["background-color", "border-color", "border-radius", "border-width", "id"]),
    pair("Carousel", &["autoplay", "interval"]),
    pair("Cascader", &["placeholder", "value"]),
    pair("Chart", &["background-color", "b1", "b2", "b3", "b4", "bar-colors", "bar-names", "bubble-size", "categories", "categories-y", "colors", "label-width", "line-color", "line-name", "line-values", "matrix", "max-value", "names", "points", "s1", "s2", "s3", "s4", "series-name", "series-name2", "series-name3", "show-value", "title", "type", "value-position", "values", "values2", "values3", "values4"]),
    pair("CheckBox", &["border-color", "border-radius", "border-width", "checked", "color", "disabled", "font-family", "font-size", "font-weight", "size", "text"]),
    pair("Code", &["background-color", "breakpoint-gutter", "code", "code-completion", "code-hover-hints", "color", "comment-color", "double-click-select-line", "font-family", "font-size", "func-color", "keyword-color", "lang", "language", "line-height", "number-color", "readonly", "read-only", "show-line-numbers", "string-color", "tab-size", "text", "type-color", "value"]),
    // Collapse 的目录项同时登记面板（Collapse）与子项（CollapseItem）可写属性：
    // mode/几何/配色由面板消费，title/content/expanded/disabled 由子项消费。
    pair("Collapse", &["arrow-color", "background-color", "border-color", "content", "content-color", "content-line-height", "content-padding", "disabled", "expanded", "header-color", "header-disabled-color", "header-disabled-text-color", "header-height", "header-hover-color", "header-hover-text-color", "header-text-color", "mode", "text", "text-color", "title"]),
    pair("ColorPicker", &["color", "format", "show-alpha", "value"]),
    pair("ContextMenu", &["close-on-click-outside", "name"]),
    pair("DatePicker", &["clearable", "day", "icon", "icon-size", "month", "placeholder", "range", "year"]),
    // 浮层三件的 `position` / `offset-x` / `offset-y` 由**布局引擎**
    // `locate.rs` 的浮层分支统一消费（`compute_floating_pos` + `floating_offset`），工厂臂不再
    // 各写一份词表。门禁③ 的字面量消费点落在 widget_trait.rs 的 Notification（position）与
    // Badge（offset-x/offset-y）臂——口径同 StackLayout.current（登记在此、读法在别处）。
    pair("Dialog", &["background-color", "border-color", "border-width", "button-font-size", "button-width", "cancel-color", "cancel-text", "closable", "confirm-color", "confirm-text", "content", "mask-closable", "modal", "offset-x", "offset-y", "position", "show-buttons", "title", "visible"]),
    pair("Divider", &["color", "font-size", "margin", "orientation", "style", "text", "text-align", "text-color", "text-offset", "thickness"]),
    pair("Drawer", &["background-color", "border-color", "border-width", "closable", "close-on-click-modal", "content", "placement", "title", "visible"]),
    // Dropdown 下拉菜单——属性按字母序登记，与工厂臂字面量一一对应（门禁②③）。
    pair("Dropdown", &["disabled", "hide-on-click", "icon", "label", "name", "placement", "size", "split", "trigger"]),
    pair("FileDialog", &["filters", "mode", "offset-x", "offset-y", "position", "title"]),
    pair("FloatLayout", &["background-color", "border-color", "border-radius", "border-width", "collapsible", "resizable", "focused", "id", "min-height", "min-width", "name", "offset-x", "offset-y", "padding", "padding-left", "padding-right", "padding-top", "padding-bottom", "position", "visible"]),
    pair("FormItem", &["font-size", "hide-required-asterisk", "label", "label-position", "label-width", "max", "maxlength", "max-length", "message", "min", "minlength", "min-length", "pattern", "prop", "required", "show-message", "type"]),
    pair("FrameAnimation", &["running"]),
    pair("FrameLayout", &["background", "background-color", "border-color", "border-radius", "border-width", "box-shadow"]),
    pair("GridLayout", &["background", "background-color", "border-color", "border-radius", "border-width", "box-shadow"]),
    // 网格视图（模型驱动 + 虚拟化）：与静态容器 `GridLayout` 是两个件，别混用。
    pair("GridView", &["background-color", "border", "border-color", "border-radius", "border-width", "cell-background-color", "cell-gap", "cell-height", "cell-width", "columns", "count", "id", "item-count", "min-cell-width", "scroll-easing", "scroll-inertia"]),
    // 通用顺序流布局：方向由 direction 决定（vertical|horizontal + v/h 简写），工厂臂与
    // 布局引擎 locate::flow_is_vertical 双处读同一属性、口径一致。
    pair("Layout", &["background", "background-color", "border-color", "border-radius", "border-width", "box-shadow", "direction"]),
    pair("HLayout", &["background", "background-color", "border-color", "border-radius", "border-width", "box-shadow"]),
    pair("Html", &["background-color", "hosts", "html", "id", "new-window", "src", "url", "visible"]),
    // advice §3：Icon 与 Image 同源渲染，缺省 fit: contain；属性集与 Image 对齐。
    pair("Icon", &["background-color", "border-color", "border-radius", "box-shadow", "fit", "rotate", "src", "tint"]),
    pair("Image", &["background-color", "border-color", "border-radius", "box-shadow", "fit", "rotate", "src", "tint"]),
    pair("Input", &["background-color", "border-color", "border-radius", "border-width", "clearable", "color", "controls", "controls-position", "disabled", "focused", "font-size", "maxlength", "minlength", "password", "password-hidden-icon", "password-visible-icon", "placeholder", "placeholder-font-color", "placeholder-font-size", "prefix-icon", "prefix-icon-height", "prefix-icon-width", "readonly", "show-password", "show-password-icon", "suffix-icon", "suffix-icon-height", "suffix-icon-width", "value"]),
    pair("Label", &["background-color", "border-color", "border-radius", "border-width", "color", "font-size", "h-align", "inline-edit", "multiline", "text", "text-direction", "v-align"]),
    pair("Link", &["color", "disabled", "font-size", "href", "icon", "target", "text", "type", "underline"]),
    pair("List", &["background-color", "border", "border-color", "border-radius", "border-width", "count", "demo-when-empty", "empty-text", "filter-by", "filter-text", "id", "item-count", "item-height", "row-gap", "row-line", "row-line-color", "row-line-width", "scroll-easing", "scroll-inertia", "sort-by", "sort-order"]),
    // Loader：运行期按需装载一段 `.ui` 片段。`source`/`active` 都可写 `{{}}` 绑定；
    // `on-loaded`/`on-unloaded` 是**回调名属性**（沿用 `#[callback]`，不新造事件类型），
    // 故登记在 ATTRS 而不是 `events()` —— 后者会被门禁④拿去 `EventType::from_str` 校验。
    pair("Loader", &["active", "as", "id", "on-loaded", "on-unloaded", "source"]),
    pair("Loading", &["background-color", "color", "show-text", "size", "text"]),
    pair("Mask", &["background-color", "close-on-click", "color", "id", "radius", "visible"]),
    pair("MenuBar", &["checked", "disabled", "enabled", "font-size", "id", "item-padding", "theme"]),
    pair("MessageBox", &["message", "offset-x", "offset-y", "position", "title", "type"]),
    pair("MouseArea", &["accepted-buttons", "background-color", "border-color", "border-radius", "border-width", "enabled", "event-throttle", "hover-enabled", "id"]),
    pair("Notification", &["duration", "message", "position", "show-close", "title", "type", "visible"]),
    pair("PathAnimation", &["auto-start", "duration", "easing", "path", "path-preset", "repeat", "rotate-along", "target"]),
    pair("PathLayout", &["distribute", "offset", "path", "path-preset", "rotate-along", "spacing"]),
    pair("Popup", &["background-color", "border-color", "border-width", "close-on-click-outside", "content", "name", "offset-x", "offset-y", "padding", "position", "shadow", "visible"]),
    pair("Preview", &["background-color", "fit", "page", "show-toolbar", "src", "type"]),
    pair("Progress", &["bar-thickness", "border-radius", "fill-color", "indeterminate", "max", "min", "orientation", "show-percentage", "status", "text-position", "track-color", "value"]),
    pair("ProgressDialog", &["max", "message", "min", "offset-x", "offset-y", "position", "progress", "title"]),
    pair("PropertyAnimation", &["auto-start", "duration", "easing", "entity", "from", "loop", "property", "reverse", "target", "to"]),
    pair("QrCode", &["background-color", "color", "data", "level", "quiet-zone", "text", "value"]),
    pair("Radio", &["border-color", "direction", "font-size", "item-height", "radio-size", "spacing"]),
    pair("Repeater", &["data", "id", "model"]),
    pair("RichEditor", &["background-color", "border-color", "border-radius", "border-width", "color", "font-size", "id", "line-height", "name", "placeholder", "readonly", "rows", "scroll-easing", "scroll-inertia", "value"]),
    pair("Scene3D", &["id"]),
    pair("ScrollView", &["background-color", "border-color", "border-radius", "border-width", "grid-color", "grid-size", "scroll-easing", "scroll-inertia", "scroll-speed", "space"]),
    pair("Select", &["background-color", "border-color", "border-radius", "border-width", "chip-font-size", "clearable", "disabled", "filterable", "multiple", "searchable"]),
    pair("Slider", &["active-icon", "end-value", "fill-color", "handle-color", "handle-height", "handle-shape", "handle-width", "hover-icon", "icon", "max", "min", "orientation", "range", "range-color", "show-marks", "show-value", "step", "track-color", "track-thickness", "value"]),
    pair("SpeedDial", &["arrangement", "background-color", "direction", "disabled", "enabled", "icon", "icon-color", "id", "item-shape", "item-size", "item-width", "name", "offset-x", "offset-y", "panel-bg-color", "panel-radius", "position", "show-panel-bg", "spacing", "visible"]),
    pair("Splitter", &["background-color", "bar-color", "bar-thickness", "collapsible", "direction", "max-ratio", "min-ratio", "ratio"]),
    pair("SpriteAnimation", &["auto-play", "background-color", "cols", "columns", "flip-horizontal", "flip-vertical", "fps", "frame-paths", "frames", "loop", "rows", "src", "total-frames"]),
    // 叠放容器：自身仅绘背景/边框/阴影；`current` 由构建期 `fold_stack_layouts` 消费
    //（非当前页折叠成 `hidden`），工厂臂不读 `current`（其字面量消费点在 Steps 臂，满足门禁③）。
    pair("StackLayout", &["background", "background-color", "border-color", "border-radius", "border-width", "box-shadow", "current"]),
    pair("Steps", &["current"]),
    // `fit` / `stream` 是 `advice §4.3` / `§6.3` 的声明源：静态写法由工厂臂
    // `surface_static_stream_attrs` 在建件期消费（运行期绑定重放走 `Surface::set_attr` 同名臂）。
    pair("Surface", &["background-color", "below-ui", "border-color", "border-radius", "border-width", "fit", "id", "stream", "z-order-on-top"]),
    pair("SwipeLayout", &["action-width", "item-height", "text"]),
    pair("Switch", &["active-image", "active-text", "checked", "color", "font-size", "inactive-color", "inactive-image", "inactive-text", "inline-prompt", "inline-text", "text-color"]),
    pair("Tab", &[ "active-value", "addable", "background-color", "border-color", "border-radius", "border-width", "closable", "id", "padding-left", "scroll-arrow-left", "scroll-arrow-next", "scroll-arrow-prev", "scroll-arrow-right", "switchable", "tab-active-bg-color", "tab-active-font-weight", "tab-active-pressed-bg-color", "tab-bg-color", "tab-font-size", "tab-height", "tab-indicator-position", "tab-item-divider", "tab-item-spacing", "tab-item-width", "tab-overflow", "tab-padding", "tab-position", "tab-strip-padding-left", "tab-style", "tab-text-active-color", "tab-text-color", "tab-width"]),
    pair("Table", &["background-color", "border", "border-color", "border-width", "checkbox-width", "column-line", "column-line-color", "column-line-width", "editable", "field", "fixed", "fixed-column-line", "fixed-column-line-color", "fixed-column-line-width", "header", "header-bg-color", "header-column-line", "header-column-line-color", "header-column-line-width", "header-height", "header-row-line", "header-row-line-color", "header-row-line-width", "header-text-color", "hover-bg-color", "row-bg-color", "row-gap", "row-height", "row-line", "row-line-color", "row-line-width", "row-style", "row-text-color", "scroll-easing", "scroll-inertia", "selectable", "selected-row", "span-method", "stripe", "stripe-bg-color", "title", "width"]),
    pair("TextArea", &["border-color", "border-radius", "border-width", "font-size", "line-height", "maxlength", "placeholder", "readonly", "resize", "rows", "scroll-easing", "scroll-inertia", "scroll-on-set", "value", "wrap"]),
    // 定时器（非可视 tick 驱动器）：`cron` 声明即走 crontab 模式，否则按 `interval` 固定频率。
    pair("Timer", &["cron", "interval", "repeat", "running", "timezone-offset"]),
    pair("ToolBar", &["button-width"]),
    pair("Tooltip", &["arrow-color", "arrow-size", "background-color", "bg-color", "border-color", "border-radius", "border-width", "delay", "direction", "font-family", "font-size", "font-weight", "gap", "max-width", "padding-h", "padding-v", "show-arrow", "target-text", "target-text-color", "text", "text-color"]),
    pair("Tree", &["background-color", "border", "border-color", "border-radius", "border-width", "auto-icon", "checkable", "drop-into", "expand-level", "expanded-keys", "filter-text", "id", "indent-width", "reapply-defaults", "row-height", "scroll-easing", "scroll-inertia", "search-fields", "search-match-key", "searchable"]),
    pair("TreeSelect", &["border-radius", "placeholder", "value"]),
    pair("Upload", &["accept", "max-files"]),
    pair("Video", &["autoplay", "background-color", "fit", "fps", "id", "loop", "src", "stream", "volume"]),
    pair("VLayout", &["background", "background-color", "border-color", "border-radius", "border-width", "box-shadow"]),
    pair("Rectangle", &["background", "background-color", "border-color", "border-radius", "border-width", "box-shadow"]),
];

/// 框架通用属性（所有组件均可书写，由布局/样式/注册表**泛化消费**，非逐 tag 工厂臂读取）。
/// 属性面板对任意组件都追加这一组；不参与「工厂消费」一致性门禁（故独立登记），
/// 但受门禁⑭「每项必须有真实消费点」约束——**登记了却没人读 = 写了不报错也完全不生效**，
/// 比没有这个属性更糟（起因正是此处漏了守卫）。
pub const UNIVERSAL_ATTRS: &[&str] = &[
    "id", "name", "class", "width", "height", "x", "y", "weight", "min-width", "min-height",
    // P1-5 容器级缩放：仅容器 tag（VLayout/HLayout/GridLayout/BoxLayout/FloatLayout 等）
    // 消费，按左上角基准等比缩放子树布局几何（消费点 `locate::component_scale`）。
    "scale",
    "max-width", "max-height", "visible", "hidden", "enabled", "disabled", "opacity",
    "margin", "padding", "background", "background-color", "color", "font-size",
    "font-family", "font-weight", "line-height", "letter-spacing", "border", "border-width", "border-color",
    // `align` / `gravity` 是 `h-align` + `v-align` 的双轴复合简写，由 locate 消费。
    // `justify-content` 只对**顺序流**容器（VLayout / HLayout）有语义——泛化登记的
    // 代价是面板上到处可见，写在叠放/网格里按「不识别即不生效」处理，不报错也不猜。
    // `border-style` 已摘除：全仓零消费点的死登记（见门禁⑭的例外表口径）。
    "border-radius", "align", "gravity", "justify-content", "draggable", "drop-target",
    // M32 通用手势：`gesture-enabled` 是注册表级 opt-in 位（BUILD_SRC apply_gesture_caps +
    // set_widget_attr 双路径消费），`gesture-threshold` 由识别器 GestureThresholds 解析。
    "gesture-enabled", "gesture-threshold",
    // 常驻层把手（值为目标层 ui_name，由注册表消费、不下发给组件）。
    "layer-dock", "layer-strip",
    // 冒泡阻断（值为 true/all 或事件名列表，由 build 阶段折叠进注册表 stop_propagation_config、
    // 不下发给组件；与 E3 global_api 共用同一配置，判据唯一）。
    "stop-propagation",
    // 通用文本溢出：`elide: start|middle|end`（省略号方向）+ `max-lines: n`（最大行数）。
    // 六件（Label/Text/Button/Tab/Table/List）各自 render 消费；并受门禁⑭约束——消费点落在
    // `locate.rs::calculate_content_size_with_context`（max-lines 截断估算行数→盒高；elide 非多行时
    // wrap_content 宽钳到声明宽），既是真效果又过门禁，不入 UNIVERSAL_ATTR_EXCEPTIONS。
    "elide", "max-lines",
    // 键盘焦点遍历：`focusable: false` 逐件退出 Tab 链、`tab-index` 覆盖树序（消费点
    // `widget_trait::collect_focus_walk`）； 无障碍数据面三属性（消费点 `widget_trait::build_a11y_nodes`）；
    // 声明式动作引用键 `action`（消费点 `widget_factory::apply_actions_rec`，值 = action id）。
    "focusable", "tab-index", "accessible-name", "accessible-role", "accessible-hidden", "action",
];

/// 别名 → 主 tag（工厂 match 臂 `| ` 分支）。仅登记主名进 ATTRS，别名供反查归一。
pub const ALIASES: &[(&str, &str)] = &[
    ("Text", "Label"),
    ("TextInput", "Input"),
    ("InputNumber", "Input"),
    ("Textarea", "TextArea"),
    ("RichText", "RichEditor"),
    ("QRCode", "QrCode"),
    ("Qrcode", "QrCode"),
    ("BarCode", "Barcode"),
    ("BARCODE", "Barcode"),
    ("SpriteAnim", "SpriteAnimation"),
    ("PropAnim", "PropertyAnimation"),
    ("ProgressBar", "Progress"),
    ("RadioGroup", "Radio"),
    ("TabControl", "Tab"),
];

/// 容器/布局类（可容纳子组件）。
pub const CONTAINERS: &[&str] = &[
    "Layout", "VLayout", "HLayout", "BoxLayout", "GridLayout", "FrameLayout", "StackLayout", "FloatLayout",
    "Splitter", "Tab", "ScrollView", "Collapse", "Canvas", "Mask", "Dialog", "Drawer",
    "Popup", "ContextMenu", "SpeedDial", "Dropdown", "PathLayout", "Carousel", "MouseArea", "Surface",
    "Html", "Swipelayout",
    // Loader 是**容器**——装载产物就写在它自身的 children 上（容器式挂载，无旁路）。
    // 它与 ScrollView/Dialog 同族：非布局容器，片段建议以单个 VLayout/HLayout 为根。
    "Loader",
];

/// 数据绑定类（支持 `data="{{list}}"` / `{{field}}` 行绑定）。
pub const DATA_BOUND: &[&str] = &["List", "GridView", "Tree", "Table", "Select", "Cascader", "TreeSelect", "Radio", "MenuBar", "ToolBar", "Steps", "Breadcrumb", "Repeater"];

/// 保留结构/元标签（命名冲突守卫的补充权威源）：这些标签**由父容器在 `create_widget`
/// 阶段就地解析并内部消费**、或为**框架特殊节点**，本身不建独立 widget、不进 `ATTRS`（非可创建
/// 组件），故不在 `is_builtin_tag` 原口径（ATTRS ∪ ALIASES）内。若不纳入保留集，自定义组件即可
/// 占用诸如 `Menu` 的名字，经 `expand_custom_components` 把 MenuBar 的 `<Menu>` 子节点当模板展开、
/// 静默破坏父容器。自定义组件 A/B 两通道注册时都经 `is_builtin_tag` 拦截，命中本表即拒绝。
///
/// 消费点（新增结构子标签时须同步此处，否则冲突守卫出现漏洞）：
/// - MenuBar：`Menu`/`MenuItem`/`MenuSeparator`（widget_trait `parse_menu_bar_items`）
/// - ToolBar：`ToolButton`；SpeedDial：`SpeedDialItem`
/// - Splitter：`SplitterPanel`（splitter `build_children`）
/// - Tab：`TabPage`/`TabItem`/`TabTemplate`/`PageTemplate`/`TabContentTemplate`（widget_factory 模板池）
/// - Select/数据行模板：`Option`/`ListItemLayout`/`TreeItemLayout`/`TableRowLayout`/`TableColumnLayout`/`Column`
/// - 框架特殊节点：`Window`（根容器）、`Component`（A 通道定义块标签）
/// -  声明式动作：`Action`（widget_factory `collect_action_definitions` 构建期从树摘除、折叠进进程级注册表，非可创建件）
/// -  状态机与隐式动画：`VisualState`/`VisualStateTransition`/`ImplicitAnimation`（widget_factory
///    `collect_state_declarations` 构建期从树摘除、登记进 `WidgetRegistry`，非可创建件、无工厂臂）
pub const RESERVED_TAGS: &[&str] = &[
    "Menu", "MenuItem", "MenuSeparator",
    "ToolButton", "SpeedDialItem", "DropdownItem",
    "SplitterPanel",
    "TabPage", "TabItem", "TabTemplate", "PageTemplate", "TabContentTemplate",
    "Option", "ListItemLayout", "TreeItemLayout", "TableRowLayout", "TableColumnLayout", "Column",
    // GridView 的单元委托模板（工厂臂就地取内层节点作模板，非可创建件）。
    "GridItemLayout",
    "Window", "Component",
    // 声明式动作结构标签：`Action` 构建期被 `collect_action_definitions` 从树中摘除、折叠进
    // 进程级 action 注册表（Button/MenuItem/ToolButton 经 `action:` 引用），非可创建件、无工厂臂。
    "Action",
    // 状态机与隐式动画结构标签：三者构建期被 `collect_state_declarations` 从树中锁步摘除
    // （同步移除 components 与 layout_results），解析后按宿主绑定名登记进 `WidgetRegistry`，
    // 运行期由 `reconcile_states` / 隐式动画拦截驱动。均非可创建件、无工厂臂。
    "VisualState", "VisualStateTransition", "ImplicitAnimation",
    // M34·T1 样式块：`Style` 构建期由 `style_sheet::extract_dsl_styles` 从树摘除、登记进
    // 全局样式规则表，非可创建件、无工厂臂；`class` 是其类选择器的数据来源（消费点
    // `huiyu-gui-ui/src/tree/style.rs`）。
    "Style",
    // 条件分支组件：`Case` / `When` / `Else` 在 `huiyu-gui-ui/src/tree/case_when.rs`
    // 解析期脱糖为普通组件树上的 `hidden` 表达式，非可创建件、无工厂臂；
    // `When` 的 `condition` 是唯一条件属性（消费点 `case_when::expand_case`）。
    "Case", "When", "Else",
];

/// 按 tag 查属性登记项。
pub fn find_attrs(tag: &str) -> Option<&'static &'static [&'static str]> {
    // 结构子节点不直接建 widget，但设计器仍需展示其属性。
    const STRUCTURAL_ATTRS: &[(&str, &[&str])] = &[
        ("Case", &[]),
        ("When", &["condition"]),
        ("Else", &[]),
        ("DropdownItem", &["command", "disabled", "divided", "icon", "label", "separator", "text"]),
        ("MenuItem", &["checked", "enabled", "label", "separator", "shortcut"]),
        ("ContextMenuItem", &["disabled", "enabled", "icon", "label", "separator", "shortcut"]),
        ("Style", &[
            "selector", "group", "private", "background-color", "color", "font-size", "font-family",
            "font-weight", "border-width", "border-color", "border-radius", "opacity", "padding", "margin",
            "hover-background-color", "hover-color", "hover-border-color",
            "pressed-background-color", "pressed-color", "pressed-border-color",
            "clicked-background-color", "clicked-color", "clicked-border-color",
            "active-background-color", "active-color", "active-border-color",
        ]),
    ];
    ATTRS.iter().chain(STRUCTURAL_ATTRS.iter()).find(|(t, _)| *t == tag).map(|(_, a)| a)
}

/// 归一别名到主 tag（主名/别名均在静态表中，返回借用不超入参生命周期）。
pub fn canonical(tag: &str) -> &str {
    for (alias, main) in ALIASES {
        if *alias == tag {
            return main;
        }
    }
    for (t, _) in ATTRS {
        if *t == tag {
            return t;
        }
    }
    tag // 未知 tag 原样返回。
}

/// 是否容器。
pub fn is_container(tag: &str) -> bool {
    CONTAINERS.contains(&tag)
}

/// 是否数据绑定组件。
pub fn is_data_bound(tag: &str) -> bool {
    DATA_BOUND.contains(&tag)
}

/// 是否保留结构/元标签（不可被自定义组件占用，见 [`RESERVED_TAGS`]）。
pub fn is_reserved_tag(tag: &str) -> bool {
    RESERVED_TAGS.contains(&tag)
}

/// 组件类别（启发式）。
pub fn category(tag: &str) -> Category {
    match tag {
        "Layout" | "VLayout" | "HLayout" | "BoxLayout" | "GridLayout" | "FrameLayout" | "StackLayout" | "FloatLayout" | "Splitter" | "PathLayout" => Category::Layout,
        "ScrollView" | "Collapse" | "Tab" | "Canvas" | "Mask" | "MouseArea" | "Surface" | "Carousel" | "Swipelayout" => Category::Container,
        "Label" | "Link" | "Divider" | "Image" | "Badge" | "QrCode" | "Barcode" | "Code" | "Tooltip" => Category::Basic,
        "Button" | "Input" | "TextArea" | "RichEditor" | "CheckBox" | "Switch" | "Radio" | "Slider" | "Select" | "ColorPicker" | "DatePicker" | "Cascader" | "TreeSelect" | "Upload" | "FormItem" => Category::Form,
        "List" | "GridView" | "Tree" | "Table" | "Repeater" | "Loader" => Category::Data,
        "Loading" | "Progress" | "Notification" | "MessageBox" | "ProgressDialog" => Category::Feedback,
        "Breadcrumb" | "Steps" | "Pagination" | "MenuBar" | "ToolBar" | "SpeedDial" | "Dropdown" => Category::Navigation,
        "Video" | "Audio" | "SpriteAnimation" | "FrameAnimation" | "Scene3D" | "Html" | "Preview" => Category::Media,
        "PropertyAnimation" | "PathAnimation" | "BehaviorAnimation" | "Timer" => Category::Animation,
        "Dialog" | "Drawer" | "Popup" | "ContextMenu" | "AnimalDialog" | "FileDialog" => Category::Overlay,
        _ => Category::Advanced,
    }
}

/// 该 tag 建议可绑定的事件名（DSL `@event`，均在 `EventType::from_str` 有效集内）。
pub fn events(tag: &str) -> &'static [&'static str] {
    match tag {
        "Input" | "TextArea" | "RichEditor" | "Code" => &["input", "change", "focus", "blur", "confirm", "clear", "keydown", "keyup"],
        "CheckBox" | "Switch" | "Radio" | "Slider" | "ColorPicker" | "Select" | "DatePicker" | "Cascader" | "TreeSelect" => &["change", "input", "focus", "blur"],
        "Button" | "Link" | "SpeedDial" | "ToolBar" => &["click", "doubleclick"],
        // Dropdown 额外绑定 @command / @visible-change 事件。
        "Dropdown" => &["click", "command", "visible-change"],
        "List" | "GridView" | "Tree" | "Table" | "Tab" | "Carousel" | "Collapse" | "MenuBar" | "Steps" | "Breadcrumb" | "Pagination" => &["click", "doubleclick", "select", "change", "scroll", "drop", "contextmenu"],
        "Dialog" | "Drawer" | "Popup" | "MessageBox" | "ProgressDialog" | "Notification" | "AnimalDialog" | "ContextMenu" | "FileDialog" => &["close", "confirm", "cancel", "triggered"],
        "Html" => &["load", "message", "navigate", "titlechange", "evalresult", "historystate"],
        // M32 通用手势：opt-in（gesture-enabled）后派发 tap/doubletap/pan/swipe/pinch 等。
        "MouseArea" | "Canvas" | "Surface" => &["click", "doubleclick", "mousedown", "mouseup", "mousemove", "mouseenter", "mouseleave", "wheel", "mousedrag", "keydown", "keyup", "contextmenu", "tap", "doubletap", "longpress", "pan", "swipe", "pinch", "rotate"],
        "Video" | "Audio" | "SpriteAnimation" | "FrameAnimation" => &["load", "ended", "time"],
        // Preview（文档预览）：翻页派发 @change（值=当前页），首次取到页面后冲刷一次 @load。
        "Preview" => &["change", "load"],
        // 定时器只有到点信号（value = 累计触发次数）。
        "Timer" => &["triggered"],
        "ScrollView" | "Splitter" => &["scroll", "sizechange", "dragstart", "dragover", "drop", "dragend"],
        "Upload" => &["change", "click", "drop"],
        _ => &["click", "change"],
    }
}

/// 依据属性名启发式推断值类型（供 B3 初分类渲染；精修枚举/默认值归 B3）。
/// 按组件与属性联合判类；同名异义项集中登记，避免污染其它组件。
pub fn attr_kind(tag: &str, name: &str) -> AttrKind {
    const OVERRIDES: &[(&str, &str, AttrKind)] = &[
        ("DropdownItem", "separator", AttrKind::Bool),
        ("DropdownItem", "divided", AttrKind::Bool),
        ("DropdownItem", "command", AttrKind::Text),
        ("MenuItem", "separator", AttrKind::Bool),
        ("ContextMenuItem", "separator", AttrKind::Bool),
        ("Breadcrumb", "separator", AttrKind::Url),
    ];
    let tag = canonical(tag);
    OVERRIDES.iter().find(|(t, n, _)| *t == tag && *n == name)
        .map(|(_, _, kind)| *kind).unwrap_or_else(|| guess_kind(name))
}

/// 封闭枚举属性的规范词表（设计器下拉选项 / 运行期校验共用同一份真源）。
///
/// 真源在 [`huiyu_gui_ui::tree::attr_enum::enum_values`]（底层 crate，core 与布局层同源）。
/// 开放式枚举属性（`type`/`mode`/`size` … 同名不同义）返回 `None`——其词表归各控件，
/// 由属性面板按 tag 另取，catalog 不假造（见模块头"枚举域精修归 B3"）。
pub fn enum_values(name: &str) -> Option<&'static [&'static str]> {
    huiyu_gui_ui::tree::attr_enum::enum_values(name)
}

pub fn guess_kind(name: &str) -> AttrKind {
    if name.contains("color") || name == "background" {
        return AttrKind::Color;
    }
    if name.ends_with("-width") || name.ends_with("-height") || name.ends_with("-thickness")
        || name.ends_with("-radius") || name.ends_with("-size") || name.ends_with("-spacing")
        || name.ends_with("-gap") || name.ends_with("-padding") || name.ends_with("-margin")
        || name.ends_with("-indent-width") || name.ends_with("-row-height") || name.ends_with("-header-height")
        || name.ends_with("-item-height") || name.ends_with("-tab-height") || name.ends_with("-line-height")
        || name == "width" || name == "height" || name == "min" || name == "max"
        || name.ends_with("-min-width") || name.ends_with("-min-height")
    {
        // 含 max/min 但非 *-width 的（如 Progress max）实为纯数值——交由下方 Number 兜底更准，
        // 这里仅对明确带尺寸语义者判 Length。
        if name == "max" || name == "min" || name == "value" {
            return AttrKind::Number;
        }
        return AttrKind::Length;
    }
    if matches!(name, "checked" | "disabled" | "enabled" | "visible" | "hidden" | "readonly" | "read-only" | "autoplay" | "loop" | "running" | "expanded" | "required" | "modal" | "indeterminate" | "multiple" | "clearable" | "show-value" | "show-text" | "show-close" | "show-zero" | "show-panel-bg" | "show-alpha" | "show-percentage" | "show-buttons" | "show-password" | "show-line-numbers" | "searchable" | "filterable" | "selectable" | "editable" | "checkable" | "multiline" | "underline" | "close-on-click" | "close-on-click-modal" | "close-on-click-outside" | "hide-on-click" | "auto-play" | "auto-start" | "hover-enabled" | "z-order-on-top" | "below-ui" | "fixed" | "draggable" | "drop-target" | "drop-into" | "reverse" | "collapsible" | "stripe" | "plain" | "round" | "circle" | "show-arrow" | "focusable" | "accessible-hidden" | "split" | "reapply-defaults") {
        return AttrKind::Bool;
    }
    if matches!(name, "orientation" | "direction" | "position" | "placement" | "type" | "status" | "mode" | "format" | "level" | "theme" | "easing" | "curve" | "style" | "fit" | "tab-style" | "tab-position" | "label-position" | "value-position" | "item-shape" | "arrangement" | "controls-position" | "password" | "range" | "resize" | "wrap" | "rotate-along" | "distribute" | "first-day-of-week" | "lang" | "language" | "trigger" | "size"
        // 三者的合法取值是封闭小词表（locate 侧按词查表，不识别即不生效）。
        // `elide` 合法取值 start|middle|end（text_overflow::Elide::from_str 解析，不识别即 none）。
        | "align" | "gravity" | "justify-content" | "h-align" | "v-align" | "elide"
        // M35 文本方向：ltr|rtl|left-to-right|right-to-left，封闭小词表，不识别回落 ltr。
        | "text-direction") {
        return AttrKind::Enum;
    }
    if matches!(name, "src" | "icon" | "href" | "url" | "html" | "frame-paths" | "path" | "path-preset" | "source" | "target" | "entity" | "separator" | "hosts" | "filters" | "accept" | "pattern" | "placeholder" | "prefix-icon" | "suffix-icon" | "active-icon" | "hover-icon" | "password-visible-icon" | "password-hidden-icon" | "show-password-icon") {
        return AttrKind::Url;
    }
    // 常驻层把手：值 = 目标层的 ui_name（字符串），同样走文本录入。
    if name == "layer-dock" || name == "layer-strip" {
        return AttrKind::Text;
    }
    if matches!(name, "text" | "title" | "message" | "content" | "code" | "label" | "prop" | "name" | "id" | "property" | "series-name" | "series-name2" | "series-name3" | "field" | "header" | "span-method" | "categories" | "categories-y" | "colors" | "points" | "matrix" | "values" | "values2" | "values3" | "target-text" | "accessible-name" | "accessible-role" | "action") {
        // 本组是「最常需要随字段刷新」的一批属性 ⇒ 引号要求见 [`AttrKind::Text`] 的注释：
        // 动态文案请写反引号模板或裸 `{{}}`，双引号 = 静态字面量。
        return AttrKind::Text;
    }
    if matches!(name, "value" | "volume" | "opacity" | "interval" | "duration" | "delay" | "fps" | "step" | "count" | "item-count" | "total-frames" | "frames" | "cols" | "rows" | "columns" | "current" | "selected-day" | "year" | "month" | "day" | "tab-size" | "scroll-speed" | "ratio" | "min-ratio" | "max-ratio" | "repeat" | "from" | "to" | "bubble-size" | "max-value" | "header-height" | "row-height" | "item-height" | "item-width" | "item-size" | "button-width" | "action-width" | "checkbox-width" | "indent-width" | "tab-height" | "tab-item-width" | "tab-padding" | "bar-thickness" | "track-thickness" | "handle-width" | "handle-height" | "radio-size" | "max-files" | "event-throttle" | "tab-index") {
        return AttrKind::Number;
    }
    if name.ends_with("-length") || name.ends_with("length") || name.starts_with("min-") || name.starts_with("max-") {
        return AttrKind::Number;
    }
    AttrKind::Other
}

/// 组件注册表条目数（供门禁与「50+ 全量登记」验收）。**内置静态口径**，不含  注册表。
pub fn registered_count() -> usize {
    ATTRS.len()
}

/// 全部登记 tag 名集合（供门禁比对工厂）。**内置静态口径**，不含  注册表。
pub fn registered_tags() -> HashSet<&'static str> {
    ATTRS.iter().map(|(t, _)| *t).collect()
}

// =============================  注册表第二来源 =============================
//
// 静态 `ATTRS` 只覆盖内置 match 臂； 两条自定义通道（A 组 DSL 模板 / B 组源码工厂）是
// **运行时注册**的，无法进 `&'static` 常量表，故本段提供动态查询层：既有门禁①–⑤仍按
// 「内置静态口径」校验（自定义名不进 match 臂，天然不破），新增门禁⑥–⑧校验第二来源。
// 同名优先级与展开阶段一致：内置 > A 模板 > B 工厂。

/// 目录条目来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogSource {
    /// 内置工厂 match 臂（静态 `ATTRS` 表）。
    Builtin,
    ///  组 DSL `Component{}` 模板（属性名取自形参表）。
    DslTemplate,
    ///  组源码工厂（属性名取自 `describe_custom_widget` 声明，未声明为空）。
    CustomWidget,
}

/// 统一目录条目（静态表或注册表第二来源）。
#[derive(Debug, Clone, PartialEq)]
pub struct CatalogEntry {
    /// 主名（已做别名归一）。
    pub tag: String,
    pub source: CatalogSource,
    /// 该 tag 特有属性（不含 UNIVERSAL 通用组，属性面板自行追加；与静态 `ATTRS` 同口径）。
    pub attrs: Vec<String>,
}

/// 按 tag 查目录：别名归一 → 内置静态表 → A 模板注册表 → B 工厂注册表。
///
/// 未命中返回 `None`；A/B 同名时 A 优先（与「布局前展开先行、工厂不可达」的运行期语义一致）。
pub fn entry(tag: &str) -> Option<CatalogEntry> {
    let main = canonical(tag);
    if let Some(attrs) = find_attrs(main) {
        return Some(CatalogEntry {
            tag: main.to_string(),
            source: CatalogSource::Builtin,
            attrs: (*attrs).iter().map(|s| s.to_string()).collect(),
        });
    }
    if let Some(def) = crate::ui::component_registry::lookup_component_def(main) {
        let mut attrs: Vec<String> = def.params.keys().cloned().collect();
        attrs.sort();
        return Some(CatalogEntry {
            tag: main.to_string(),
            source: CatalogSource::DslTemplate,
            attrs,
        });
    }
    if crate::ui::custom_widget::is_registered_custom_widget(main) {
        return Some(CatalogEntry {
            tag: main.to_string(),
            source: CatalogSource::CustomWidget,
            attrs: crate::ui::custom_widget::custom_widget_attrs(main),
        });
    }
    None
}

/// 全部注册表（A ∪ B）条目，供设计器工具箱追加；按主名排序，A/B 同名只出 A 一条。
pub fn custom_entries() -> Vec<CatalogEntry> {
    let mut out = Vec::new();
    for name in crate::ui::component_registry::list_component_defs() {
        if let Some(e) = entry(&name) {
            out.push(e);
        }
    }
    for name in crate::ui::custom_widget::list_custom_widgets() {
        // A 同名已收录则跳过（双通道不双列）。
        if crate::ui::component_registry::is_registered_custom(&name) {
            continue;
        }
        if let Some(e) = entry(&name) {
            out.push(e);
        }
    }
    out.sort_by(|a, b| a.tag.cmp(&b.tag));
    out
}

/// 全量条目数 = 内置静态 + 注册表第二来源（C1 验收口径；`registered_count()` 保持内置口径不动）。
pub fn total_registered_count() -> usize {
    registered_count() + custom_entries().len()
}

// =============================  工具箱 + 默认模板（catalog 权威源）=============================
//
// 与  A2 一脉相承：设计器工具箱清单与拖入模板的「组件有哪些属性、默认值几何」知识，
// 权威家在本目录—— designer 不再手写 `PALETTE`/`make_template`（拆除的应用影子）。
// 下方 `TOOLBOX`（tag→中文显示名）与 `TEMPLATES`（tag→默认属性 + 示例子件）为逐 tag 元数据，
// 与 `ATTRS`/工厂臂一致性由本模块末尾门禁⑨–⑪钉住（新增组件忘了登记工具箱/模板即报警）。

/// 工具箱条目：`(tag, 中文显示名)`。顺序即工具箱展示顺序（按 [`category`] 分组排列）。
///
/// 只列内置主名（别名不入箱，避免重复）；应用侧自定义组件（第二来源）由 designer 经
/// [`custom_entries`] 追加在内置项之后，不进本静态表。
pub const TOOLBOX: &[(&str, &str)] = &[
    // —— 布局 Layout ——
    ("Layout", "通用布局 Layout（direction 切换纵/横）"),
    ("VLayout", "纵向布局 VLayout"),
    ("HLayout", "横向布局 HLayout"),
    ("BoxLayout", "盒式布局 BoxLayout"),
    ("GridLayout", "网格布局 GridLayout"),
    ("FloatLayout", "浮动布局 FloatLayout"),
    ("FrameLayout", "帧布局 FrameLayout"),
    ("StackLayout", "叠放布局 StackLayout"),
    ("Splitter", "分隔面板 Splitter"),
    ("PathLayout", "路径布局 PathLayout"),
    // —— 容器 Container ——
    ("ScrollView", "滚动视图 ScrollView"),
    ("Tab", "选项卡 Tab"),
    ("Collapse", "折叠面板 Collapse"),
    ("Carousel", "走马灯 Carousel"),
    ("Canvas", "自由画布 Canvas"),
    ("MouseArea", "鼠标区域 MouseArea"),
    ("Surface", "曲面 Surface"),
    // —— 基础 Basic ——
    ("Label", "标签 Label"),
    ("Link", "链接 Link"),
    ("Divider", "分隔线 Divider"),
    ("Image", "图片 Image"),
    ("Badge", "徽标 Badge"),
    ("QrCode", "二维码 QrCode"),
    ("Barcode", "条形码 Barcode"),
    ("Code", "代码块 Code"),
    ("Tooltip", "提示气泡 Tooltip"),
    // —— 表单 Form ——
    ("Button", "按钮 Button"),
    ("Input", "输入框 Input"),
    ("TextArea", "多行文本 TextArea"),
    ("RichEditor", "富文本编辑器 RichEditor"),
    ("CheckBox", "复选框 CheckBox"),
    ("Switch", "开关 Switch"),
    ("Radio", "单选框 Radio"),
    ("Slider", "滑块 Slider"),
    ("Select", "下拉选择 Select"),
    ("ColorPicker", "颜色选择器 ColorPicker"),
    ("DatePicker", "日期选择器 DatePicker"),
    ("Cascader", "级联选择器 Cascader"),
    ("TreeSelect", "树形选择器 TreeSelect"),
    ("Upload", "上传 Upload"),
    // —— 数据 Data ——
    ("List", "列表 List"),
    // 模型驱动的网格（卡片墙 / 图标宫格），与静态容器 `GridLayout` 分列。
    ("GridView", "网格视图 GridView"),
    ("Tree", "树形控件 Tree"),
    ("Table", "表格 Table"),
    ("Repeater", "重复器 Repeater"),
    // 运行期按需装载/卸载一段片段（与解析期内联的 `Include` 分工不同，见 documents/zh/loader.md）。
    ("Loader", "动态装载 Loader"),
    // —— 反馈 Feedback ——
    ("Progress", "进度条 Progress"),
    ("Loading", "加载中 Loading"),
    // —— 导航 Navigation ——
    ("Steps", "步骤条 Steps"),
    ("Breadcrumb", "面包屑 Breadcrumb"),
    ("MenuBar", "菜单栏 MenuBar"),
    ("ToolBar", "工具栏 ToolBar"),
    ("SpeedDial", "悬浮按钮 SpeedDial"),
    ("Dropdown", "下拉菜单 Dropdown"),
    // —— 媒体 Media ——
    ("Video", "视频 Video"),
    ("Audio", "音频 Audio"),
    ("SpriteAnimation", "精灵动画 SpriteAnimation"),
    ("Html", "网页 Html"),
    ("Preview", "文档预览 Preview"),
];

/// 工具箱清单（designer 读此派生条目，仓内不再手写 PALETTE）。
pub fn toolbox() -> &'static [(&'static str, &'static str)] {
    TOOLBOX
}

/// 拖入模板的示例子件（容器类附带，插入画布即见区域与嵌套结构；叶子类不配）。
#[derive(Debug, Clone, Copy)]
pub struct TemplateChild {
    pub tag: &'static str,
    /// 子件默认属性（值 = DSL 字面量原文，同 [`TemplateSpec::props`]）。
    pub props: &'static [(&'static str, &'static str)],
}

/// 拖入工具箱项时在画布生成的默认节点模板。
///
/// `props` = 根节点默认属性（值存 DSL 字面量原文：文本含双引号、尺寸带单位、颜色带 `#`）；
/// `children` = 示例子件。designer 据本表 + 框架 CST（`UiNode::set_attr_raw`/`to_styled`）渲染，
/// 不再手搓逐 tag 硬编码。落点为具体布局时的尺寸自适应仍属交互编排，留 designer 侧。
#[derive(Debug, Clone, Copy)]
pub struct TemplateSpec {
    pub props: &'static [(&'static str, &'static str)],
    pub children: &'static [TemplateChild],
}

/// 叶子模板的空子件占位（多数叶子类复用）。
const T_LEAF_EMPTY: &[TemplateChild] = &[];

/// 逐 tag 默认模板表（键为主名）。designer 拖入时按 [`template`] 取用。
pub const TEMPLATES: &[(&str, TemplateSpec)] = &[
    // ===================== 布局 Layout =====================
    (
        "Layout",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "wrap_content"), ("direction", "vertical"), ("space", "8px"),
                ("padding", "12px"), ("background-color", "#eef1f6"), ("border", "1px solid #b8c2d0"),
                ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"通用布局 · 子项 1\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"通用布局 · 子项 2\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
            ],
        },
    ),
    (
        "VLayout",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "wrap_content"), ("space", "8px"),
                ("padding", "12px"), ("background-color", "#eef1f6"), ("border", "1px solid #b8c2d0"),
                ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"纵向布局 · 子项 1\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"纵向布局 · 子项 2\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
            ],
        },
    ),
    (
        "HLayout",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "wrap_content"), ("space", "8px"),
                ("padding", "12px"), ("background-color", "#eef1f6"), ("border", "1px solid #b8c2d0"),
                ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"横向布局 · 子项 1\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"横向布局 · 子项 2\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
            ],
        },
    ),
    (
        "BoxLayout",
        TemplateSpec {
            // 叠放容器：必须定高（wrap_content 会塌成一行），子件按 h-align/v-align 错开落位。
            props: &[
                ("width", "match_parent"), ("height", "160px"), ("h-align", "center"), ("v-align", "center"),
                ("background-color", "#eef1f6"), ("border", "1px solid #b8c2d0"), ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"盒式布局 · 叠放层\""), ("font-size", "15px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content"), ("h-align", "center"), ("v-align", "center")] },
                TemplateChild { tag: "Label", props: &[("text", "\"子件共占同一区域，按 h-align / v-align 定位\""), ("font-size", "11px"), ("color", "#8a8a95"), ("width", "wrap_content"), ("height", "wrap_content"), ("h-align", "center"), ("v-align", "bottom")] },
            ],
        },
    ),
    (
        "GridLayout",
        TemplateSpec {
            // 单元格缺省按容器等分，需定高 + 显式列数才不塌行。
            props: &[
                ("width", "match_parent"), ("space", "8px"), ("padding", "12px"),
                ("background-color", "#eef1f6"), ("border", "1px solid #b8c2d0"), ("border-radius", "8px"),
                ("height", "120px"), ("columns", "3"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"网格项 1\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"网格项 2\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"网格项 3\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
            ],
        },
    ),
    (
        "FloatLayout",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "200px"), ("background-color", "#eef1f6"),
                ("border", "1px solid #b8c2d0"), ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"浮动子件\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content"), ("x", "16px"), ("y", "16px")] },
            ],
        },
    ),
    (
        "FrameLayout",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "160px"), ("h-align", "center"), ("v-align", "center"),
                ("background-color", "#eef1f6"), ("border", "1px solid #b8c2d0"), ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"帧布局 · 叠放层\""), ("font-size", "15px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content"), ("h-align", "center"), ("v-align", "center")] },
                TemplateChild { tag: "Label", props: &[("text", "\"与 BoxLayout 同义（后声明者覆盖在上层）\""), ("font-size", "11px"), ("color", "#8a8a95"), ("width", "wrap_content"), ("height", "wrap_content"), ("h-align", "center"), ("v-align", "bottom")] },
            ],
        },
    ),
    (
        "StackLayout",
        TemplateSpec {
            // 叠放容器：只渲染 `current` 当前页，非当前页不建控件、不进布局。
            // 需定高（wrap_content 会塌成当前页高），各子件共占同一区域、按 h-align/v-align 落位。
            props: &[
                ("width", "match_parent"), ("height", "160px"), ("current", "0"),
                ("h-align", "center"), ("v-align", "center"),
                ("background-color", "#eef1f6"), ("border", "1px solid #b8c2d0"), ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"叠放页 0（当前可见）\""), ("font-size", "15px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"叠放页 1（current=1 才显示）\""), ("font-size", "15px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
            ],
        },
    ),
    (
        "Splitter",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "160px"), ("direction", "horizontal"), ("ratio", "0.5"),
                ("background-color", "#eef1f6"), ("border", "1px solid #b8c2d0"), ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"分隔面板 · 子项 1\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"分隔面板 · 子项 2\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
            ],
        },
    ),
    (
        "PathLayout",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "200px"), ("background-color", "#eef1f6"),
                ("border", "1px solid #b8c2d0"), ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"路径项 · 子项 1\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"路径项 · 子项 2\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
            ],
        },
    ),
    // ===================== 容器 Container =====================
    (
        "ScrollView",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "200px"), ("background-color", "#f7f8fa"),
                ("border", "1px solid #d0d7e2"), ("border-radius", "8px"),
            ],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"滚动内容项 1\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"滚动内容项 2\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
                TemplateChild { tag: "Label", props: &[("text", "\"滚动内容项 3\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
            ],
        },
    ),
    (
        "Tab",
        TemplateSpec {
            props: &[
                ("width", "320px"), ("height", "160px"), ("background-color", "#eef1f6"),
                ("border", "1px solid #b8c2d0"), ("border-radius", "8px"),
            ],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Collapse",
        TemplateSpec {
            props: &[("title", "\"折叠面板\""), ("content", "\"面板内容\""), ("width", "match_parent"), ("expanded", "true")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Carousel",
        TemplateSpec {
            props: &[
                ("width", "320px"), ("height", "160px"), ("background-color", "#eef1f6"),
                ("border", "1px solid #b8c2d0"), ("border-radius", "8px"),
            ],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Canvas",
        TemplateSpec {
            props: &[("width", "match_parent"), ("height", "200px"), ("background-color", "#ffffff"), ("border", "1px solid #d0d7e2")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "MouseArea",
        TemplateSpec {
            props: &[("width", "match_parent"), ("height", "120px"), ("background-color", "#eef1f6")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Surface",
        TemplateSpec {
            props: &[("width", "match_parent"), ("height", "160px"), ("background-color", "#e9edf3"), ("border-radius", "10px")],
            children: T_LEAF_EMPTY,
        },
    ),
    // ===================== 基础 Basic =====================
    (
        "Label",
        TemplateSpec {
            props: &[("text", "\"标签文本\""), ("font-size", "15px"), ("color", "#1f2329")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Link",
        TemplateSpec {
            props: &[("text", "\"超链接\""), ("href", "\"https://example.com\""), ("color", "#0a7fd4")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Divider",
        TemplateSpec {
            props: &[("width", "match_parent"), ("height", "1px"), ("orientation", "horizontal"), ("color", "#e4e7ed")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Image",
        TemplateSpec {
            props: &[("src", "\"assets/image/logo.png\""), ("width", "80px"), ("height", "80px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Badge",
        TemplateSpec {
            props: &[("value", "5"), ("background-color", "#f56c6c"), ("color", "#ffffff")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "QrCode",
        TemplateSpec {
            props: &[("value", "\"https://huiyu.dev\""), ("width", "120px"), ("height", "120px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Barcode",
        TemplateSpec {
            props: &[("value", "\"123456789012\""), ("width", "220px"), ("height", "70px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Code",
        TemplateSpec {
            props: &[("language", "\"rust\""), ("text", "\"代码块示例\""), ("width", "match_parent"), ("height", "120px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Tooltip",
        TemplateSpec {
            props: &[("text", "\"提示内容\""), ("target-text", "\"悬停查看\"")],
            children: T_LEAF_EMPTY,
        },
    ),
    // ===================== 表单 Form =====================
    (
        "Button",
        TemplateSpec {
            props: &[
                ("text", "\"按钮\""), ("width", "120px"), ("height", "40px"), ("color", "#ffffff"),
                ("background-color", "#0a7fd4"), ("border-radius", "6px"),
            ],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Input",
        TemplateSpec {
            props: &[("placeholder", "\"请输入\""), ("width", "220px"), ("height", "34px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "TextArea",
        TemplateSpec {
            props: &[("placeholder", "\"请输入内容\""), ("width", "match_parent"), ("height", "90px"), ("rows", "3")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "RichEditor",
        TemplateSpec {
            props: &[("placeholder", "\"富文本编辑\""), ("width", "match_parent"), ("height", "140px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "CheckBox",
        TemplateSpec {
            props: &[("text", "\"复选项\""), ("checked", "true")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Switch",
        TemplateSpec {
            props: &[("checked", "true")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Radio",
        TemplateSpec {
            props: &[("width", "200px"), ("height", "32px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Slider",
        TemplateSpec {
            props: &[("value", "40"), ("width", "220px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Select",
        TemplateSpec {
            props: &[("placeholder", "\"请选择\""), ("width", "200px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "ColorPicker",
        TemplateSpec {
            props: &[("color", "\"#0a7fd4\""), ("width", "120px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "DatePicker",
        TemplateSpec {
            props: &[("placeholder", "\"选择日期\""), ("width", "200px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Cascader",
        TemplateSpec {
            props: &[("placeholder", "\"请选择\""), ("width", "200px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "TreeSelect",
        TemplateSpec {
            props: &[("placeholder", "\"请选择\""), ("width", "200px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Upload",
        TemplateSpec {
            props: &[("width", "220px"), ("height", "120px")],
            children: T_LEAF_EMPTY,
        },
    ),
    // ===================== 数据 Data =====================
    (
        "List",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "160px"), ("item-height", "36px"),
                ("background-color", "#f7f8fa"), ("border", "1px solid #d0d7e2"),
            ],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "GridView",
        TemplateSpec {
            // 网格必须**定高**（wrap_content 会塌成可视区一行），单元委托
            // `GridItemLayout` 由用户在源码视图补（同 List 的 `ListItemLayout`，不进模板子件
            // 是因为门禁⑪ 只认可创建 tag，结构标签会判为悬空）。
            props: &[
                ("width", "match_parent"), ("height", "200px"), ("columns", "4"),
                ("cell-height", "72px"), ("cell-gap", "8px"),
                ("background-color", "#f7f8fa"), ("border", "1px solid #d0d7e2"),
            ],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Tree",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "180px"), ("background-color", "#f7f8fa"),
                ("border", "1px solid #d0d7e2"),
            ],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Table",
        TemplateSpec {
            props: &[
                ("width", "match_parent"), ("height", "180px"), ("header", "\"名称,数量,状态\""),
                ("background-color", "#f7f8fa"),
            ],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Repeater",
        TemplateSpec {
            // 重复器：绑定视图 Vec 字段（model/data），直接子节点为委托模板，逐项克隆注入父布局容器。
            props: &[("model", "{{items}}")],
            children: &[
                TemplateChild { tag: "Label", props: &[("text", "\"{{name}}\""), ("font-size", "14px"), ("color", "#1f2329"), ("width", "wrap_content"), ("height", "wrap_content")] },
            ],
        },
    ),
    (
        "Loader",
        TemplateSpec {
            // 动态装载器：子节点**不写在 DSL 里**（装载产物由 `source` 指向的片段提供），
            // 故模板只给声明与一个占位高度——`active` 留缺省即「声明了就该在」。
            props: &[
                ("source", "\"ui/part/header.ui\""), ("width", "match_parent"), ("height", "120px"),
            ],
            children: T_LEAF_EMPTY,
        },
    ),
    // ===================== 反馈 Feedback =====================
    (
        "Progress",
        TemplateSpec {
            props: &[("value", "60"), ("width", "220px"), ("height", "12px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Loading",
        TemplateSpec {
            props: &[("text", "\"加载中\""), ("color", "#0a7fd4")],
            children: T_LEAF_EMPTY,
        },
    ),
    // ===================== 导航 Navigation =====================
    (
        "Steps",
        TemplateSpec {
            props: &[("current", "1"), ("width", "match_parent")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Breadcrumb",
        TemplateSpec {
            props: &[("width", "match_parent")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "MenuBar",
        TemplateSpec {
            props: &[("width", "match_parent"), ("height", "32px"), ("background-color", "#2d2d31")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "ToolBar",
        TemplateSpec {
            props: &[("width", "match_parent"), ("height", "40px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "SpeedDial",
        TemplateSpec {
            props: &[("icon", "\"assets/image/add-2.png\""), ("background-color", "#0a7fd4")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Dropdown",
        TemplateSpec {
            props: &[("label", "\"更多操作\""), ("trigger", "click"), ("placement", "bottom-start")],
            children: T_LEAF_EMPTY,
        },
    ),
    // ===================== 媒体 Media =====================
    (
        "Video",
        TemplateSpec {
            props: &[("src", "\"assets/video/demo.mp4\""), ("width", "320px"), ("height", "180px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Audio",
        TemplateSpec {
            props: &[("src", "\"assets/audio/demo.mp3\"")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "SpriteAnimation",
        TemplateSpec {
            props: &[("src", "\"assets/image/sprite.png\""), ("width", "120px"), ("height", "120px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Html",
        TemplateSpec {
            props: &[("url", "\"https://example.com\""), ("width", "match_parent"), ("height", "240px")],
            children: T_LEAF_EMPTY,
        },
    ),
    (
        "Preview",
        TemplateSpec {
            props: &[("src", "\"assets/docs/demo.pdf\""), ("width", "match_parent"), ("height", "360px"), ("show-toolbar", "true")],
            children: T_LEAF_EMPTY,
        },
    ),
];

/// 按 tag（别名归一后）取默认模板；未登记返 `None`（自定义组件/未知 tag 由 designer 兜底）。
pub fn template(tag: &str) -> Option<&'static TemplateSpec> {
    let main = canonical(tag);
    TEMPLATES.iter().find(|(t, _)| *t == main).map(|(_, s)| s)
}

// ============================= 一致性门禁测试 =============================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::EventType;

    /// 工厂源码（create_widget 所在文件）——权威 tag/attr 源。
    const FACTORY_SRC: &str = include_str!("component/widget/widget_trait.rs");
    /// 滚动容器源码——M106·X1 后它兼任 ScrollView 部分属性的**唯一消费点**（见门禁③ 的委托表）。
    const SCROLLVIEW_SRC: &str = include_str!("component/widget/scrollview.rs");
    /// Tree 控件源码——可绑定展开态等属性在 `Tree::set_attr` 消费（绑定重放路径）。
    const TREE_SRC: &str = include_str!("component/widget/tree.rs");

    fn factory_arm_tags() -> Vec<String> {
        // 抽取 create_widget_inner 的 8 空格缩进 match 臂首 tag（`"Tag" =>` / `"Tag" | ...`）。
        let mut tags = Vec::new();
        let mut in_fn = false;
        for line in FACTORY_SRC.lines() {
            if line.starts_with("pub fn create_widget(") {
                in_fn = true;
                continue;
            }
            if !in_fn {
                continue;
            }
            if let Some(rest) = line.strip_prefix("        ")
                && let Some(after_q) = rest.strip_prefix('"')
                    && let Some(end) = after_q.find('"') {
                        let name = &after_q[..end];
                        if name.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
                            tags.push(name.to_string());
                        }
                    }
            if line.starts_with('}') {
                break; // create_widget_inner 结束
            }
        }
        tags
    }

    #[test]
    fn catalog_has_50_plus_components() {
        assert!(registered_count() >= 50, "登记组件数应 ≥ 50，实际 {}", registered_count());
    }

    /// 门禁①：工厂每个 match 臂（含主名与别名）都在 catalog 可解析（登记主名 + 别名归一）。
    #[test]
    fn every_factory_tag_is_registered() {
        let registered = registered_tags();
        let mut missing = Vec::new();
        for t in factory_arm_tags() {
            let known = registered.contains(t.as_str())
                || ALIASES.iter().any(|(a, _)| *a == t)
                || registered.contains(canonical_leak(&t).as_str());
            if !known {
                missing.push(t);
            }
        }
        assert!(missing.is_empty(), "以下工厂 tag 未登记进 catalog: {:?}", missing);
    }

    fn canonical_leak(tag: &str) -> String {
        for (alias, main) in ALIASES {
            if *alias == tag {
                return main.to_string();
            }
        }
        tag.to_string()
    }

    /// 门禁②：catalog 每个 tag 确为工厂可构造（源码含 `"Tag"` 字面量）。
    #[test]
    fn every_catalog_tag_is_constructible() {
        let mut ghost = Vec::new();
        for (tag, _) in ATTRS {
            let needle = format!("\"{}\"", tag);
            if !FACTORY_SRC.contains(&needle) {
                ghost.push(*tag);
            }
        }
        assert!(ghost.is_empty(), "catalog 登记了工厂不认识的 tag: {:?}", ghost);
    }

    /// 逐轴对齐属性的字面量消费点自  起**只在主引擎出现**（见下面
    /// [`LAYOUT_ENGINE_CONSUMED`]）：属性名 → 该项在 `LOCATE_SRC` 里必须存在的字面量。
    ///
    /// 四向内边距另在门禁③ 的逐 tag 委托表中核对 get_padding 函数体。
    const LAYOUT_ENGINE_CONSUMED: &[(&str, &str)] = &[("h-align", "h-align"), ("v-align", "v-align")];

    /// 同名不同义的合法工厂臂：(tag, attr) 在工厂里消费的是**控件自己的属性**，
    /// 与布局引擎按父容器定位子件的同名属性不是一回事，不算「两份词表」退化。
    /// Pagination 的 `h-align` 决定内部页码条整体靠左/靠右，不是父容器给它的定位。
    const WIDGET_LOCAL_ALIGN: &[(&str, &str)] = &[("Pagination", "h-align")];

    /// 只收当前 tag 的工厂臂与它实际调用的本文件辅助函数；注释和其它臂不算消费点。
    fn factory_attr_literals(src: &str) -> std::collections::HashMap<String, HashSet<String>> {
        use syn::visit::Visit;
        #[derive(Default)]
        struct Refs { literals: HashSet<String>, calls: HashSet<String> }
        impl<'ast> Visit<'ast> for Refs {
            fn visit_lit_str(&mut self, lit: &'ast syn::LitStr) {
                self.literals.insert(lit.value());
            }
            fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
                if let syn::Expr::Path(path) = &*call.func
                    && path.path.segments.len() == 1 {
                        self.calls.insert(path.path.segments[0].ident.to_string());
                    }
                syn::visit::visit_expr_call(self, call);
            }
        }
        let file = syn::parse_file(src).expect("工厂必须是有效 Rust");
        let funcs: std::collections::HashMap<_, _> = file.items.iter().filter_map(|item| {
            if let syn::Item::Fn(f) = item { Some((f.sig.ident.to_string(), f)) } else { None }
        }).collect();
        let factory = funcs["create_widget_inner"];
        let arms = factory.block.stmts.iter().find_map(|stmt| {
            if let syn::Stmt::Expr(syn::Expr::Match(m), _) = stmt { Some(&m.arms) } else { None }
        }).expect("create_widget_inner 应有 tag match");
        let mut out = std::collections::HashMap::new();
        for arm in arms {
            let mut tags = Refs::default();
            tags.visit_pat(&arm.pat);
            let mut refs = Refs::default();
            refs.visit_expr(&arm.body);
            let mut visited = HashSet::new();
            while let Some(call) = refs.calls.iter().next().cloned() {
                refs.calls.remove(&call);
                // 子件走自己的 tag；不可沿 create_widget 递归把全厂属性合进当前 tag。
                if call.starts_with("create_widget") || !visited.insert(call.clone()) { continue; }
                if let Some(helper) = funcs.get(&call) { refs.visit_block(&helper.block); }
            }
            for tag in tags.literals { out.insert(tag, refs.literals.clone()); }
        }
        out
    }

    /// 主引擎代消费项也检查具体函数体，不能只在整文件按名字放行。
    fn consumer_literals(src: &str) -> std::collections::HashMap<String, HashSet<String>> {
        use syn::visit::Visit;
        #[derive(Default)]
        struct Literals(HashSet<String>);
        impl<'ast> Visit<'ast> for Literals {
            fn visit_lit_str(&mut self, lit: &'ast syn::LitStr) { self.0.insert(lit.value()); }
        }
        #[derive(Default)]
        struct Functions(std::collections::HashMap<String, HashSet<String>>);
        impl<'ast> Visit<'ast> for Functions {
            fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
                let mut literals = Literals::default();
                literals.visit_block(&f.block);
                self.0.insert(f.sig.ident.to_string(), literals.0);
            }
            fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
                let mut literals = Literals::default();
                literals.visit_block(&f.block);
                self.0.insert(f.sig.ident.to_string(), literals.0);
            }
        }
        let mut funcs = Functions::default();
        funcs.visit_file(&syn::parse_file(src).unwrap());
        funcs.0
    }

    /// 门禁③：逐 (tag, attr) 检查工厂消费，不能借其它组件的同名属性过关。
    #[test]
    fn every_catalog_attr_is_consumed() {
        let mut bad = Vec::new();
        let factory = factory_attr_literals(FACTORY_SRC);
        let locate = consumer_literals(LOCATE_SRC);
        let build = consumer_literals(BUILD_SRC);
        let loader = consumer_literals(include_str!("component/widget/loader.rs"));
        let scrollview = consumer_literals(SCROLLVIEW_SRC);
        let tree = consumer_literals(TREE_SRC);
        let locate_non_test = strip_test_modules(LOCATE_SRC);
        for (tag, attrs) in ATTRS {
            for a in *attrs {
                if factory.get(*tag).is_some_and(|literals| literals.contains(*a)) {
                    continue;
                }
                let delegated = match (*tag, *a) {
                    ("Button", "padding-left" | "padding-top" | "padding-right" | "padding-bottom") => Some((&locate, "get_padding")),
                    ("AnimalDialog" | "Dialog" | "FileDialog" | "FloatLayout" | "MessageBox" | "Popup" | "ProgressDialog" | "SpeedDial", "position") => Some((&locate, "get_position_str")),
                    ("AnimalDialog" | "Dialog" | "FileDialog" | "FloatLayout" | "MessageBox" | "Popup" | "ProgressDialog" | "SpeedDial", "offset-x" | "offset-y") => Some((&locate, "floating_offset")),
                    ("Loader", "active") => Some((&loader, "decl_of")),
                    ("StackLayout", "current") => Some((&build, "fold_stack_layouts")),
                    // M106·X1：内容子树的拼装与 `space` 取值都收进了宿主那个唯一出口（两处各取一次会
                    // 拿不同版本的单位折算，详见 `wrap_content_template` 的文档）⇒ 工厂臂不再出现该字面量。
                    ("ScrollView", "space") => Some((&scrollview, "wrap_content_template")),
                    // Tree 的可绑定展开/图标开关由 `Tree::set_attr` 在 `{{}}` 绑定重放时消费，
                    // 建件臂不重复落值（避免在数据到达前就短路最后展开态）。
                    ("Tree", "auto-icon" | "expand-level" | "expanded-keys") => Some((&tree, "set_attr")),
                    // 行/页签模板子件的 `inline-edit` 由 Tree::is_inline_edit_target 识别，
                    // 供双击事件回传原文字精确矩形，不建独立 widget。
                    ("Label", "inline-edit") => Some((&tree, "is_inline_edit_target")),
                    _ => None,
                };
                if let Some((functions, name)) = delegated {
                    assert!(functions.get(name).is_some_and(|literals| literals.contains(*a)), "{tag}.{a} 的委托函数 {name} 未消费此属性");
                    continue;
                }
                match LAYOUT_ENGINE_CONSUMED.iter().find(|(name, _)| name == a) {
                    // 核销项：字面量必须真的落在布局引擎非测试段，否则仍是无人消费。
                    Some((_, expect)) => {
                        assert!(
                            locate_non_test.contains(&format!("\"{}\"", expect)),
                            "{} 登记为「由主引擎出口消费」，但 locate.rs 非测试段找不到 \"{}\" 字面量",
                            a,
                            expect
                        );
                    }
                    None => bad.push(format!("{}.{}", tag, a)),
                }
            }
        }
        assert!(bad.is_empty(), "catalog 含工厂未消费的属性名: {:?}", bad);
    }

    #[test]
    fn m43_attribute_check_does_not_borrow_from_other_tags_or_comments() {
        let factory = factory_attr_literals(r#"
            fn read_icon() { get_attr("icon"); }
            fn create_widget_inner() { match tag {
                "Button" => { read_icon(); },
                "DatePicker" => { /* get_attr("icon") */ get_attr("year"); },
                _ => {}
            } }
        "#);
        assert!(factory["Button"].contains("icon"));
        assert!(!factory["DatePicker"].contains("icon"));
        assert!(factory["DatePicker"].contains("year"));
    }

    #[test]
    fn m43_same_attribute_name_has_tag_specific_kind() {
        for tag in ["DropdownItem", "MenuItem", "ContextMenuItem"] {
            assert_eq!(attr_kind(tag, "separator"), AttrKind::Bool);
        }
        assert_eq!(attr_kind("Breadcrumb", "separator"), AttrKind::Url);
        assert_eq!(attr_kind("DropdownItem", "command"), AttrKind::Text);
        assert!(find_attrs("DropdownItem").unwrap().contains(&"separator"));
    }

    /// 门禁③ 核销表的反向追踪：核销项如今若在工厂源码里又出现了字面量（把读法改回去、
    /// 或有人图省事在工厂臂再解析一遍属性），就该摘掉条目——留着会让两条通路同时成立、
    /// 「单一出口」重新变成两份词表。
    #[test]
    fn layout_engine_consumed_exceptions_are_still_needed() {
        let factory_non_test = strip_test_modules(FACTORY_SRC);
        // 逐 tag 分辨：只有工厂里出现「未被登记为同名不同义」的消费点才算陈旧。
        // 否则 Pagination 这类控件自身的 `h-align`（内部页码条对齐）会被误判成
        // 把布局引擎的父容器定位属性又解析了一遍。
        let per_tag = factory_attr_literals(FACTORY_SRC);
        let stale: Vec<&str> = LAYOUT_ENGINE_CONSUMED
            .iter()
            .filter(|(a, _)| {
                if !factory_non_test.contains(&format!("\"{}\"", a)) {
                    return false;
                }
                per_tag.iter().any(|(tag, lits)| {
                    lits.contains(*a)
                        && !WIDGET_LOCAL_ALIGN.iter().any(|(t, n)| t == tag && n == a)
                })
            })
            .map(|(a, _)| *a)
            .collect();
        assert!(
            stale.is_empty(),
            "LAYOUT_ENGINE_CONSUMED 以下条目在工厂源码里又有字面量消费点、应摘除: {:?}",
            stale
        );
    }

    /// 门禁④：catalog 每个事件名都是 EventType::from_str 有效 DSL 名。
    #[test]
    fn every_catalog_event_is_valid() {
        let mut bad = Vec::new();
        for (tag, _) in ATTRS {
            for e in events(tag) {
                if EventType::from_dsl(e).is_none() {
                    bad.push(format!("{}.@{}", tag, e));
                }
            }
        }
        assert!(bad.is_empty(), "catalog 含非法事件名: {:?}", bad);
    }

    /// 门禁⑤：容器判定与数据绑定判定的 tag 均为已登记 tag（不悬空）。
    #[test]
    fn container_and_databound_tags_exist() {
        let reg = registered_tags();
        let mut bad = Vec::new();
        for c in CONTAINERS {
            if !reg.contains(*c) && *c != "Swipelayout" {
                bad.push((*c, "container"));
            }
        }
        for d in DATA_BOUND {
            if !reg.contains(*d) {
                bad.push((*d, "databound"));
            }
        }
        assert!(bad.is_empty(), "分类表引用未登记 tag: {:?}", bad);
    }

    #[test]
    fn guess_kind_sanity() {
        assert_eq!(guess_kind("background-color"), AttrKind::Color);
        assert_eq!(guess_kind("checked"), AttrKind::Bool);
        assert_eq!(guess_kind("width"), AttrKind::Length);
        assert_eq!(guess_kind("value"), AttrKind::Number);
        assert_eq!(guess_kind("orientation"), AttrKind::Enum);
        assert_eq!(guess_kind("src"), AttrKind::Url);
    }

    /// 门禁⑮（词表一致性）：凡 `enum_values` 给出封闭词表的属性，`guess_kind` 必须归 Enum；
    /// 词表非空且与分类同源，防"面板给了下拉、类型却判成文本"这组分叉。
    #[test]
    fn closed_enum_vocabs_are_classified_as_enum() {
        for name in ["direction", "orientation", "fit", "text-direction", "elide", "h-align", "v-align"] {
            let values = enum_values(name).unwrap_or_else(|| panic!("{name} 应有封闭词表"));
            assert!(!values.is_empty(), "{name} 词表不应为空");
            assert_eq!(guess_kind(name), AttrKind::Enum, "{name} 有词表却未归 Enum");
        }
        // 开放式枚举属性不得以词表冒充（词表归各控件，catalog 不假造）。
        assert_eq!(enum_values("type"), None);
        assert_eq!(enum_values("mode"), None);
    }

    // ----------  注册表第二来源门禁 ----------

    /// 门禁⑥（C1）：A 组 DSL 模板注册后进目录——entry 命中、属性=形参名排序、全量计数增一。
    #[test]
    fn second_source_dsl_template_entry() {
        use crate::ui::component_registry::{register_component_def, ComponentDef};
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
        use std::collections::HashMap;

        let overridden = register_component_def(ComponentDef {
            name: "M22CatCard".to_string(),
            template: Component::new("Component".to_string()),
            params: HashMap::from([
                ("text".to_string(), AttrValue::String("总分".to_string())),
                ("max-score".to_string(), AttrValue::Number(100.0, None)),
            ]),
        });
        assert!(!overridden, "唯一名首注不应报告覆盖");

        let e = entry("M22CatCard").expect("A 模板应命中 catalog 第二来源");
        assert_eq!(e.source, CatalogSource::DslTemplate);
        assert_eq!(
            e.attrs,
            vec!["max-score".to_string(), "text".to_string()],
            "属性名应取自形参表并排序"
        );
        assert!(
            total_registered_count() > registered_count(),
            "全量口径应大于内置静态口径"
        );
        assert!(custom_entries().iter().any(|x| x.tag == "M22CatCard"));
    }

    /// 门禁⑦（C1）：B 组工厂经 describe_custom_widget 声明后属性进目录；未声明仍命中但属性表为空。
    #[test]
    fn second_source_custom_widget_entry() {
        use crate::ui::custom_widget::{describe_custom_widget, register_custom_widget, CustomWidget};
        use huiyu_gui_ui::tree::locate::LayoutResult;
        use huiyu_gui_ui::tree::tokenizer::Component;

        fn dummy(_: &Component, _: &LayoutResult, _: f32) -> Option<Box<dyn CustomWidget>> {
            None
        }

        describe_custom_widget("M22CatGauge", &["value", "max"]);
        register_custom_widget("M22CatGauge", dummy);
        let e = entry("M22CatGauge").expect("B 工厂应命中 catalog 第二来源");
        assert_eq!(e.source, CatalogSource::CustomWidget);
        assert!(e.attrs.contains(&"value".to_string()) && e.attrs.contains(&"max".to_string()));

        // 未声明属性的工厂：仍进目录，属性表为空。
        register_custom_widget("M22CatBare", dummy);
        let bare = entry("M22CatBare").expect("未声明属性的 B 工厂也应命中");
        assert!(bare.attrs.is_empty(), "未声明时属性表应为空");
    }

    /// 门禁⑧（C1）：双通道同名时 entry 与 custom_entries 均 A 优先、不双列（与展开阶段语义一致）。
    #[test]
    fn second_source_same_name_prefers_dsl() {
        use crate::ui::component_registry::{register_component_def, ComponentDef};
        use crate::ui::custom_widget::{describe_custom_widget, register_custom_widget, CustomWidget};
        use huiyu_gui_ui::tree::locate::LayoutResult;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
        use std::collections::HashMap;

        register_component_def(ComponentDef {
            name: "M22CatDup".to_string(),
            template: Component::new("Component".to_string()),
            params: HashMap::from([("title".to_string(), AttrValue::String("d".to_string()))]),
        });
        fn dummy(_: &Component, _: &LayoutResult, _: f32) -> Option<Box<dyn CustomWidget>> {
            None
        }
        describe_custom_widget("M22CatDup", &["other"]);
        register_custom_widget("M22CatDup", dummy);

        assert_eq!(
            entry("M22CatDup").expect("同名应命中").source,
            CatalogSource::DslTemplate,
            "entry 同名时 A 优先"
        );
        let listed = custom_entries().into_iter().filter(|x| x.tag == "M22CatDup").count();
        assert_eq!(listed, 1, "custom_entries 同名不应双列");
    }

    // ----------  工具箱/默认模板门禁 ----------

    /// 门禁⑨（L2）：工具箱每项都必须是已登记主名（非别名、不可造），防往箱里塞渲染不了的组件。
    #[test]
    fn every_toolbox_tag_is_constructible() {
        let reg = registered_tags();
        let mut bad = Vec::new();
        for (tag, _) in TOOLBOX {
            if !reg.contains(*tag) || canonical(tag) != *tag {
                bad.push(*tag);
            }
        }
        assert!(bad.is_empty(), "工具箱含未登记/非主名 tag: {:?}", bad);
    }

    /// 门禁⑩（L2）：工具箱每项都应有默认模板且含至少一条属性，保证拖入画布后预览可见
    /// （新增组件忘了登记模板时报警）。
    #[test]
    fn every_toolbox_tag_has_visible_template() {
        let mut missing = Vec::new();
        for (tag, _) in TOOLBOX {
            match template(tag) {
                Some(spec) if !spec.props.is_empty() => {}
                _ => missing.push(*tag),
            }
        }
        assert!(missing.is_empty(), "以下工具箱组件无默认模板或模板无属性: {:?}", missing);
    }

    /// 门禁⑪（L2）：模板表键与示例子件 tag 均为已登记 tag（不悬空）。
    #[test]
    fn template_tags_all_registered() {
        let reg = registered_tags();
        let mut bad = Vec::new();
        for (tag, spec) in TEMPLATES {
            if !reg.contains(*tag) {
                bad.push(*tag);
            }
            for c in spec.children {
                if !reg.contains(c.tag) {
                    bad.push(c.tag);
                }
            }
        }
        assert!(bad.is_empty(), "模板表引用未登记 tag: {:?}", bad);
    }

    /// 门禁⑫（L2）：工具箱显示名非空且含 tag 本体（搜索框按中文名/英文标签双路过滤的前提）。
    #[test]
    fn toolbox_labels_contain_tag() {
        let mut bad = Vec::new();
        for (tag, label) in TOOLBOX {
            if label.trim().is_empty() || !label.contains(tag) {
                bad.push((*tag, *label));
            }
        }
        assert!(bad.is_empty(), "工具箱显示名异常: {:?}", bad);
    }

    /// 门禁⑬（命名冲突守卫）：`RESERVED_TAGS` 每一项都必须①命中 `is_reserved_tag`、
    /// ②最终被 `is_builtin_tag` 判定为占用（守卫真生效）、③不得与可创建主名(`ATTRS`)或别名重复
    /// （重复即把可创建组件误当结构标签保留，说明登记错位——保留表只应收「非可创建、父容器就地消费」者）。
    #[test]
    fn reserved_tags_are_structural_and_guarded() {
        use crate::ui::component_registry::is_builtin_tag;
        let reg = registered_tags();
        let aliases: Vec<&str> = ALIASES.iter().map(|(a, _)| *a).collect();
        let mut bad = Vec::new();
        for t in RESERVED_TAGS {
            if !is_reserved_tag(t) {
                bad.push((*t, "not-reserved"));
            }
            if !is_builtin_tag(t) {
                bad.push((*t, "not-caught-by-guard"));
            }
            if reg.contains(*t) || aliases.contains(t) {
                bad.push((*t, "already-constructible"));
            }
        }
        assert!(bad.is_empty(), "RESERVED_TAGS 登记异常: {:?}", bad);
    }

    // ----------  泛化消费属性门禁 ----------

    /// 布局定位源码——`UNIVERSAL_ATTRS` 里尺寸 / 对齐 / 显隐类属性的实际消费点之一。
    const LOCATE_SRC: &str = include_str!("../../huiyu-gui-ui/src/tree/locate.rs");
    /// 构建期源码——注册表折叠（常驻层把手、冒泡阻断）等泛化属性在此消费。
    const BUILD_SRC: &str = include_str!("ui/widget_factory.rs");

    /// 当前**确实没有**消费点的 `UNIVERSAL_ATTRS` 项，须逐条给出一行理由。
    ///
    /// 这张表的意义不是放行，而是把「空头登记」变成必须显式认领、且会被反向追踪的成本
    /// （配套门禁 `universal_attr_exceptions_are_still_needed` 会盯着修好后忘摘的条目）。
    ///
    ///  后本表为空：原先唯一条目 `opacity` 已接上真消费点（渲染层 alpha 作用域，
    /// 见 widget_trait.rs 的 `ALPHA_OWN` 唯一真源）⇒ 依反向追踪门禁必须摘除。
    /// 表体与三条配套门禁刻意保留为空集 —— 它们是机制，不是为某一项而设。
    const UNIVERSAL_ATTR_EXCEPTIONS: &[(&str, &str)] = &[
        // M34·T1：`class` 的真消费点在 `huiyu-gui-ui/src/tree/style.rs::comp_class_list`
        // （样式块选择器命中），不在工厂臂 / locate / widget_factory 这三份扫描源码里。
        ("class", "M34·T1 样式选择器消费点 huiyu-gui-ui/src/tree/style.rs::comp_class_list"),
    ];

    /// 只保留**非测试代码**：逐个删掉 `#[cfg(test)]` 紧随其后的 `mod … { … }` 整块。
    ///
    /// 为什么必须剥：属性名的字面量在本仓的测试夹具里遍地都是（例如新加的对齐用例直接写
    /// `["gravity", "align"]` 作参数）。不剥的话，「实现被删光、只剩测试」这种最该拉响的
    /// 情形会被当成「有消费点」放过去，门禁就白立了。
    ///
    /// 实现是从属性后第一个 `{` 起做大括号配平；字符串字面量里的括号不参与识别，
    /// 因此误差只可能往「多删一点」的方向偏（门禁变严、宁可误报），不会漏报。
    fn strip_test_modules(src: &str) -> String {
        const ATTR: &str = "#[cfg(test)]";
        let mut out = String::with_capacity(src.len());
        let mut rest = src;
        while let Some(at) = rest.find(ATTR) {
            out.push_str(&rest[..at]);
            let head = rest[at + ATTR.len()..].trim_start();
            // 只摘测试模块；函数/静态项上的 cfg(test) 属性本身跳过即可，其内容照常保留。
            if !(head.starts_with("mod ") || head.starts_with("pub mod ") || head.starts_with("pub(crate) mod ")) {
                rest = &rest[at + ATTR.len()..];
                continue;
            }
            let body = if let Some(i) = head.find('{') { &head[i..] } else {
                rest = &rest[at + ATTR.len()..];
                continue;
            };
            let mut depth = 0i32;
            let mut cut = body.len();
            for (i, ch) in body.char_indices() {
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            cut = i + 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            rest = &body[cut..];
        }
        out.push_str(rest);
        out
    }

    /// 三处权威消费面的非测试源码拼接体（工厂臂 / 布局 / 构建期）。
    fn universal_attr_scan_set() -> [String; 3] {
        [
            strip_test_modules(FACTORY_SRC),
            strip_test_modules(LOCATE_SRC),
            strip_test_modules(BUILD_SRC),
        ]
    }

    /// 门禁⑭：`UNIVERSAL_ATTRS` 每一项都必须在「工厂臂 / 布局 / 构建」三处之一
    /// 以 `"{attr}"` 字面量出现；未出现者必须落在 [`UNIVERSAL_ATTR_EXCEPTIONS`] 里并写明理由。
    ///
    /// 立此门禁的是一条真实缺陷：`align` / `gravity` 长期只登记在表里、全仓无人读取，
    /// 设计器属性面板却把它当合法项渲染出来 —— 用户写了不报错、也完全不生效，
    /// 比压根没有这个属性更误导。只把属性摘掉而不留守卫 = 同一个坑再踩一次。
    ///
    /// 口径局限（诚实标注）：本门禁是**源码字面量**级真验证（与门禁③同族），能拦
    /// 「登记了但完全没人读」，拦不住「读了但读错分支」—— 后者仍由各条金标测试负责。
    #[test]
    fn every_universal_attr_has_a_consumption_point() {
        let scanned = universal_attr_scan_set();
        let mut bad = Vec::new();
        for a in UNIVERSAL_ATTRS {
            let needle = format!("\"{}\"", a);
            if scanned.iter().any(|src| src.contains(&needle)) {
                continue;
            }
            if !UNIVERSAL_ATTR_EXCEPTIONS.iter().any(|(e, _)| e == a) {
                bad.push(*a);
            }
        }
        assert!(
            bad.is_empty(),
            "UNIVERSAL_ATTRS 含无人消费的属性名（写了既不报错、也完全不生效）: {:?}\n\
             —— 要么补上消费点，要么显式登记进 UNIVERSAL_ATTR_EXCEPTIONS 并写明理由",
            bad
        );
    }

    /// 门禁⑭配套（反向追踪）：例外表里的每一项此刻仍须**无人消费**；
    /// 一旦属性被接上了消费点，就必须把例外条目摘掉，免得这张表积累陈旧的「永久豁免」。
    #[test]
    fn universal_attr_exceptions_are_still_needed() {
        let scanned = universal_attr_scan_set();
        let stale: Vec<&str> = UNIVERSAL_ATTR_EXCEPTIONS
            .iter()
            .filter(|(a, _)| scanned.iter().any(|src| src.contains(&format!("\"{}\"", a))))
            .map(|(a, _)| *a)
            .collect();
        assert!(
            stale.is_empty(),
            "UNIVERSAL_ATTR_EXCEPTIONS 以下条目已有消费点、应摘除: {:?}",
            stale
        );
    }

    /// 门禁⑭配套（表体卫生）：例外条目必须带上一行理由，长度阈值挡住「理由: 待定」这类占位。
    #[test]
    fn universal_attr_exceptions_carry_reasons() {
        let bad: Vec<&str> = UNIVERSAL_ATTR_EXCEPTIONS
            .iter()
            .filter(|(_, reason)| reason.trim().len() < 10)
            .map(|(a, _)| *a)
            .collect();
        assert!(bad.is_empty(), "以下例外未写清理由: {:?}", bad);
    }

    /// 门禁⑭的**机器自检**：`strip_test_modules` 必须真的从三个扫描文件里删掉东西。
    ///
    /// 这条不是冗余：如果哪天 `#[cfg(test)]` 的书写形态变了（属性与 `mod` 之间插了别的
    /// 属性、或测试改放独立目录），剥离会悄悄退化成空操作；而测试夹具里遍地是
    /// `"gravity"` 这类字面量，届时门禁⑭将永远绿灯 —— 静默失效比报错更难发现。
    #[test]
    fn strip_test_modules_actually_strips() {
        let sources = [
            ("component/widget/widget_trait.rs", FACTORY_SRC),
            ("huiyu-gui-ui/src/tree/locate.rs", LOCATE_SRC),
            ("ui/widget_factory.rs", BUILD_SRC),
        ];
        for (name, src) in sources {
            let stripped = strip_test_modules(src);
            assert!(
                stripped.len() < src.len(),
                "{name} 没被剥出任何测试模块，门禁⑭将静默失效（测试字面量会被当成消费点）"
            );
            assert!(
                !stripped.contains("mod tests {"),
                "{name} 剥离后仍残留测试模块本体，门禁⑭的扫描集不可信"
            );
        }
    }
}
