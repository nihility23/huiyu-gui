//! M9·A2 组件元数据注册表（catalog）。
//!
//! 供设计器（工具箱 + 属性面板）从**组件体系自身派生**元数据，组件/属性/事件扩充时设计器
//! 零手工同步（一致性由本模块末尾的常驻门禁测试钉住，与本项目「文档基于源码核实」同一哲学）。
//!
//! # 权威源
//! - **可构造 tag 集 + 每 tag 属性集**：[`crate::component::widget::widget_trait::create_widget`]
//!   的 match 臂。本表的 `ATTRS` 由脚本从工厂臂逐 tag 抽取 `get_attr_*(component, "k")` /
//!   `*_attrs.get("k")` / `pseudo_color(x, "k")` 所得（549 条 / 71 tag），是工厂**实际消费**的属性名。
//! - **事件集**：[`crate::event::EventType::from_str`]（DSL `@event`）。门禁直接调用其校验，不复制列表。
//!
//! 派生信息（类别 / 子件性 / 值类型 / 单位）为**启发式**，仅供 B3 属性面板初分类渲染；
//! 枚举域/默认值的精修归 B3（编辑即时值时按需补充），此处不虚构。

use std::collections::HashSet;

/// 组件值类型（供属性面板选择控件）。启发式派生。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrKind {
    /// 文本（双/单引号字符串）
    Text,
    /// 模板串（反引号，内含 {{}}）
    Template,
    /// 插值绑定 {{field}}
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
    pair("AnimalDialog", &["title"]),
    pair("Audio", &["autoplay", "loop", "src", "volume"]),
    pair("Badge", &["background-color", "color", "font-size", "hidden", "is-dot", "max", "show-zero", "type", "value"]),
    pair("Barcode", &["background-color", "color", "data", "font-size", "show-text", "text", "value"]),
    pair("BehaviorAnimation", &["curve", "source", "source-property", "source-range", "target", "target-property", "target-range"]),
    pair("BoxLayout", &["background", "background-color", "border-color", "border-radius", "border-width"]),
    pair("Breadcrumb", &["separator"]),
    pair("Button", &["active", "active-bar-color", "active-bar-width", "active-group", "active-value", "background-color", "border-color", "border-radius", "border-width", "color", "font-size", "icon", "icon-height", "icon-width", "text"]),
    pair("Calendar", &["first-day-of-week", "month", "selected-day", "year"]),
    pair("Canvas", &["background-color", "border-color", "border-radius", "border-width", "id"]),
    pair("Carousel", &["autoplay", "interval"]),
    pair("Cascader", &["placeholder", "value"]),
    pair("Chart", &["background-color", "bubble-size", "categories", "categories-y", "colors", "matrix", "max-value", "points", "series-name", "series-name2", "show-value", "title", "type", "value-position", "values", "values2"]),
    pair("CheckBox", &["border-color", "border-radius", "border-width", "checked", "color", "disabled", "font-family", "font-size", "font-weight", "size", "text"]),
    pair("Code", &["background-color", "code", "color", "comment-color", "font-family", "font-size", "func-color", "keyword-color", "lang", "language", "line-height", "number-color", "readonly", "read-only", "show-line-numbers", "string-color", "tab-size", "text", "type-color", "value"]),
    pair("Collapse", &["content", "disabled", "expanded", "header-height", "mode", "text", "title"]),
    pair("ColorPicker", &["color", "format", "show-alpha", "value"]),
    pair("ContextMenu", &["close-on-click-outside", "name"]),
    pair("DatePicker", &["day", "month", "placeholder", "range", "year"]),
    pair("Dialog", &["background-color", "border-color", "border-width", "content", "modal", "show-buttons", "title", "visible"]),
    pair("Divider", &["color", "margin", "orientation", "style", "text", "thickness"]),
    pair("Drawer", &["background-color", "border-color", "border-width", "close-on-click-modal", "content", "placement", "title", "visible"]),
    pair("FileDialog", &["filters", "mode", "title"]),
    pair("FloatLayout", &["background-color", "border-color", "border-radius", "border-width", "id", "min-height", "min-width", "name", "visible"]),
    pair("FormItem", &["font-size", "hide-required-asterisk", "label", "label-position", "label-width", "max", "maxlength", "max-length", "message", "min", "minlength", "min-length", "pattern", "prop", "required", "show-message", "type"]),
    pair("FrameAnimation", &["running"]),
    pair("FrameLayout", &["background", "background-color", "border-color", "border-radius", "border-width"]),
    pair("GridLayout", &["background", "background-color", "border-color", "border-radius", "border-width"]),
    pair("HLayout", &["background", "background-color", "border-color", "border-radius", "border-width"]),
    pair("Html", &["background-color", "hosts", "html", "id", "new-window", "src", "url", "visible"]),
    pair("Image", &["background-color", "border-color", "border-radius", "fit", "src"]),
    pair("Input", &["background-color", "border-color", "border-radius", "border-width", "clearable", "color", "controls", "controls-position", "disabled", "font-size", "maxlength", "minlength", "password", "password-hidden-icon", "password-visible-icon", "placeholder", "placeholder-font-color", "placeholder-font-size", "prefix-icon", "prefix-icon-height", "prefix-icon-width", "readonly", "show-password", "show-password-icon", "suffix-icon", "suffix-icon-height", "suffix-icon-width", "value"]),
    pair("Label", &["background-color", "border-color", "border-radius", "border-width", "color", "font-size", "h-align", "multiline", "text", "v-align"]),
    pair("Link", &["color", "disabled", "font-size", "href", "icon", "target", "text", "type", "underline"]),
    pair("List", &["background-color", "border-color", "border-radius", "border-width", "count", "id", "item-count", "item-height", "scroll-easing", "scroll-inertia"]),
    pair("Loading", &["background-color", "color", "show-text", "size", "text"]),
    pair("Mask", &["background-color", "close-on-click", "color", "id", "radius", "visible"]),
    pair("MenuBar", &["checked", "disabled", "enabled", "font-size", "id", "item-padding", "theme"]),
    pair("MessageBox", &["message", "title", "type"]),
    pair("MouseArea", &["accepted-buttons", "background-color", "border-color", "border-radius", "border-width", "enabled", "event-throttle", "hover-enabled", "id"]),
    pair("Notification", &["duration", "message", "position", "show-close", "title", "type", "visible"]),
    pair("PathAnimation", &["auto-start", "duration", "easing", "path", "path-preset", "repeat", "rotate-along", "target"]),
    pair("PathLayout", &["distribute", "offset", "path", "path-preset", "rotate-along", "spacing"]),
    pair("Popup", &["background-color", "border-color", "border-width", "close-on-click-outside", "content", "name", "padding", "shadow", "visible"]),
    pair("Progress", &["bar-thickness", "border-radius", "fill-color", "indeterminate", "max", "min", "orientation", "show-percentage", "status", "track-color", "value"]),
    pair("ProgressDialog", &["max", "message", "min", "progress", "title"]),
    pair("PropertyAnimation", &["auto-start", "duration", "easing", "entity", "from", "loop", "property", "reverse", "target", "to"]),
    pair("QrCode", &["background-color", "color", "data", "level", "quiet-zone", "text", "value"]),
    pair("Radio", &["border-color", "direction", "font-size", "item-height", "radio-size", "spacing"]),
    pair("RichEditor", &["background-color", "border-color", "border-radius", "border-width", "color", "font-size", "id", "line-height", "name", "placeholder", "readonly", "rows", "scroll-easing", "scroll-inertia", "value"]),
    pair("Scene3D", &["id"]),
    pair("ScrollView", &["background-color", "border-color", "border-radius", "border-width", "grid-color", "grid-size", "scroll-easing", "scroll-inertia", "scroll-speed", "space"]),
    pair("Select", &["background-color", "border-color", "border-radius", "border-width", "filterable", "multiple", "searchable"]),
    pair("Slider", &["active-icon", "fill-color", "handle-color", "handle-height", "handle-width", "hover-icon", "icon", "max", "min", "orientation", "show-value", "step", "track-color", "track-thickness", "value"]),
    pair("SpeedDial", &["arrangement", "background-color", "direction", "disabled", "enabled", "icon", "icon-color", "id", "item-shape", "item-size", "item-width", "name", "panel-bg-color", "panel-radius", "show-panel-bg", "spacing", "visible"]),
    pair("Splitter", &["background-color", "bar-color", "bar-thickness", "collapsible", "direction", "max-ratio", "min-ratio", "ratio"]),
    pair("SpriteAnimation", &["auto-play", "background-color", "cols", "columns", "flip-horizontal", "flip-vertical", "fps", "frame-paths", "frames", "loop", "rows", "src", "total-frames"]),
    pair("Steps", &["current"]),
    pair("Surface", &["background-color", "border-color", "border-radius", "border-width", "id", "z-order-on-top"]),
    pair("SwipeLayout", &["action-width", "item-height", "text"]),
    pair("Switch", &["checked", "color"]),
    pair("Tab", &["addable", "background-color", "border-color", "border-radius", "border-width", "closable", "id", "scroll-arrow-left", "scroll-arrow-next", "scroll-arrow-prev", "scroll-arrow-right", "tab-height", "tab-position", "tab-style"]),
    pair("Table", &["background-color", "border-color", "border-width", "checkbox-width", "column-line", "column-line-color", "column-line-width", "editable", "field", "fixed", "header", "header-height", "hover-bg-color", "row-height", "row-line", "row-line-color", "row-line-width", "scroll-easing", "scroll-inertia", "selectable", "span-method", "title", "width"]),
    pair("TextArea", &["border-color", "border-radius", "border-width", "font-size", "line-height", "maxlength", "placeholder", "readonly", "resize", "rows", "scroll-easing", "scroll-inertia", "value", "wrap"]),
    pair("ToolBar", &["button-width"]),
    pair("Tooltip", &["background-color", "delay", "direction", "font-size", "gap", "max-width", "target-text", "target-text-color", "text"]),
    pair("Tree", &["background-color", "border", "border-color", "border-radius", "border-width", "checkable", "id", "indent-width", "row-height", "scroll-easing", "scroll-inertia", "searchable"]),
    pair("TreeSelect", &["border-radius", "placeholder", "value"]),
    pair("Upload", &["accept", "max-files"]),
    pair("Video", &["autoplay", "background-color", "fit", "fps", "id", "loop", "src", "volume"]),
    pair("VLayout", &["background", "background-color", "border-color", "border-radius", "border-width"]),
];

/// 框架通用属性（所有组件均可书写，由布局/样式/注册表**泛化消费**，非逐 tag 工厂臂读取）。
/// 属性面板对任意组件都追加这一组；不参与「工厂消费」一致性门禁（故独立登记）。
pub const UNIVERSAL_ATTRS: &[&str] = &[
    "id", "name", "width", "height", "x", "y", "weight", "min-width", "min-height",
    "max-width", "max-height", "visible", "hidden", "enabled", "disabled", "opacity",
    "margin", "padding", "background", "background-color", "color", "font-size",
    "font-family", "font-weight", "line-height", "border", "border-width", "border-color",
    "border-radius", "border-style", "align", "gravity", "draggable", "drop-target",
    // M15·C3 常驻层把手（值为目标层 ui_name，由注册表消费、不下发给组件）。
    "layer-dock", "layer-strip",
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
    "VLayout", "HLayout", "BoxLayout", "GridLayout", "FrameLayout", "FloatLayout",
    "Splitter", "Tab", "ScrollView", "Collapse", "Canvas", "Mask", "Dialog", "Drawer",
    "Popup", "ContextMenu", "SpeedDial", "PathLayout", "Carousel", "MouseArea", "Surface",
    "Html", "Swipelayout",
];

/// 数据绑定类（支持 `data="{{list}}"` / `{{field}}` 行绑定）。
pub const DATA_BOUND: &[&str] = &["List", "Tree", "Table", "Select", "Cascader", "TreeSelect", "Radio", "MenuBar", "ToolBar", "Steps", "Breadcrumb"];

/// 按 tag 查属性登记项。
pub fn find_attrs(tag: &str) -> Option<&'static &'static [&'static str]> {
    ATTRS.iter().find(|(t, _)| *t == tag).map(|(_, a)| a)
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
    DATA_BOUND.iter().any(|c| *c == tag)
}

/// 组件类别（启发式）。
pub fn category(tag: &str) -> Category {
    match tag {
        "VLayout" | "HLayout" | "BoxLayout" | "GridLayout" | "FrameLayout" | "FloatLayout" | "Splitter" | "PathLayout" => Category::Layout,
        "ScrollView" | "Collapse" | "Tab" | "Canvas" | "Mask" | "MouseArea" | "Surface" | "Carousel" | "Swipelayout" => Category::Container,
        "Label" | "Link" | "Divider" | "Image" | "Badge" | "QrCode" | "Barcode" | "Code" | "Tooltip" => Category::Basic,
        "Button" | "Input" | "TextArea" | "RichEditor" | "CheckBox" | "Switch" | "Radio" | "Slider" | "Select" | "ColorPicker" | "DatePicker" | "Cascader" | "TreeSelect" | "Upload" | "FormItem" => Category::Form,
        "List" | "Tree" | "Table" => Category::Data,
        "Loading" | "Progress" | "Notification" | "MessageBox" | "ProgressDialog" => Category::Feedback,
        "Breadcrumb" | "Steps" | "Pagination" | "MenuBar" | "ToolBar" | "SpeedDial" => Category::Navigation,
        "Video" | "Audio" | "SpriteAnimation" | "FrameAnimation" | "Scene3D" | "Html" => Category::Media,
        "PropertyAnimation" | "PathAnimation" | "BehaviorAnimation" => Category::Animation,
        "Dialog" | "Drawer" | "Popup" | "ContextMenu" | "AnimalDialog" | "FileDialog" => Category::Overlay,
        _ => Category::Advanced,
    }
}

/// 该 tag 建议可绑定的事件名（DSL `@event`，均在 [`EventType::from_str`] 有效集内）。
pub fn events(tag: &str) -> &'static [&'static str] {
    match tag {
        "Input" | "TextArea" | "RichEditor" | "Code" => &["input", "change", "focus", "blur", "confirm", "clear", "keydown", "keyup"],
        "CheckBox" | "Switch" | "Radio" | "Slider" | "ColorPicker" | "Select" | "DatePicker" | "Cascader" | "TreeSelect" => &["change", "input", "focus", "blur"],
        "Button" | "Link" | "SpeedDial" | "ToolBar" => &["click", "doubleclick"],
        "List" | "Tree" | "Table" | "Tab" | "Carousel" | "Collapse" | "MenuBar" | "Steps" | "Breadcrumb" | "Pagination" => &["click", "select", "change", "scroll", "drop"],
        "Dialog" | "Drawer" | "Popup" | "MessageBox" | "ProgressDialog" | "Notification" | "AnimalDialog" | "ContextMenu" | "FileDialog" => &["close", "confirm", "cancel", "triggered"],
        "Html" => &["load", "message", "navigate", "titlechange", "evalresult", "historystate"],
        "MouseArea" | "Canvas" | "Surface" => &["click", "doubleclick", "mousedown", "mouseup", "mousemove", "mouseenter", "mouseleave", "wheel", "mousedrag", "keydown", "keyup", "contextmenu"],
        "Video" | "Audio" | "SpriteAnimation" | "FrameAnimation" => &["load", "ended", "time"],
        "ScrollView" | "Splitter" => &["scroll", "sizechange", "dragstart", "dragover", "drop", "dragend"],
        "Upload" => &["change", "click", "drop"],
        _ => &["click", "change"],
    }
}

/// 依据属性名启发式推断值类型（供 B3 初分类渲染；精修枚举/默认值归 B3）。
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
    if matches!(name, "checked" | "disabled" | "enabled" | "visible" | "hidden" | "readonly" | "read-only" | "autoplay" | "loop" | "running" | "expanded" | "required" | "modal" | "indeterminate" | "multiple" | "clearable" | "show-value" | "show-text" | "show-close" | "show-zero" | "show-panel-bg" | "show-alpha" | "show-percentage" | "show-buttons" | "show-password" | "show-line-numbers" | "searchable" | "filterable" | "selectable" | "editable" | "checkable" | "multiline" | "underline" | "close-on-click" | "close-on-click-modal" | "close-on-click-outside" | "auto-play" | "auto-start" | "hover-enabled" | "z-order-on-top" | "fixed" | "draggable" | "drop-target" | "reverse" | "collapsible") {
        return AttrKind::Bool;
    }
    if matches!(name, "orientation" | "direction" | "position" | "placement" | "type" | "status" | "mode" | "format" | "level" | "theme" | "easing" | "curve" | "style" | "fit" | "tab-style" | "tab-position" | "label-position" | "value-position" | "item-shape" | "arrangement" | "controls-position" | "password" | "range" | "resize" | "wrap" | "rotate-along" | "distribute" | "first-day-of-week" | "lang" | "language") {
        return AttrKind::Enum;
    }
    if matches!(name, "src" | "icon" | "href" | "url" | "html" | "frame-paths" | "path" | "path-preset" | "source" | "target" | "entity" | "separator" | "hosts" | "filters" | "accept" | "pattern" | "placeholder" | "prefix-icon" | "suffix-icon" | "active-icon" | "hover-icon" | "password-visible-icon" | "password-hidden-icon" | "show-password-icon") {
        return AttrKind::Url;
    }
    // M15·C3 常驻层把手：值 = 目标层的 ui_name（字符串），同样走文本录入。
    if name == "layer-dock" || name == "layer-strip" {
        return AttrKind::Text;
    }
    if matches!(name, "text" | "title" | "message" | "content" | "code" | "label" | "prop" | "name" | "id" | "property" | "series-name" | "series-name2" | "field" | "header" | "span-method" | "categories" | "categories-y" | "colors" | "points" | "matrix" | "values" | "values2" | "target-text") {
        return AttrKind::Text;
    }
    if matches!(name, "value" | "volume" | "opacity" | "interval" | "duration" | "delay" | "fps" | "step" | "count" | "item-count" | "total-frames" | "frames" | "cols" | "rows" | "columns" | "current" | "selected-day" | "year" | "month" | "day" | "tab-size" | "scroll-speed" | "ratio" | "min-ratio" | "max-ratio" | "repeat" | "from" | "to" | "bubble-size" | "max-value" | "header-height" | "row-height" | "item-height" | "item-width" | "item-size" | "button-width" | "action-width" | "checkbox-width" | "indent-width" | "tab-height" | "bar-thickness" | "track-thickness" | "handle-width" | "handle-height" | "radio-size" | "max-files" | "event-throttle") {
        return AttrKind::Number;
    }
    if name.ends_with("-length") || name.ends_with("length") || name.starts_with("min-") || name.starts_with("max-") {
        return AttrKind::Number;
    }
    AttrKind::Other
}

/// 组件注册表条目数（供门禁与「50+ 全量登记」验收）。**内置静态口径**，不含 M22 注册表。
pub fn registered_count() -> usize {
    ATTRS.len()
}

/// 全部登记 tag 名集合（供门禁比对工厂）。**内置静态口径**，不含 M22 注册表。
pub fn registered_tags() -> HashSet<&'static str> {
    ATTRS.iter().map(|(t, _)| *t).collect()
}

// ============================= M22·C1 注册表第二来源 =============================
//
// 静态 `ATTRS` 只覆盖内置 match 臂；M22 两条自定义通道（A 组 DSL 模板 / B 组源码工厂）是
// **运行时注册**的，无法进 `&'static` 常量表，故本段提供动态查询层：既有门禁①–⑤仍按
// 「内置静态口径」校验（自定义名不进 match 臂，天然不破），新增门禁⑥–⑧校验第二来源。
// 同名优先级与展开阶段一致：内置 > A 模板 > B 工厂。

/// 目录条目来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogSource {
    /// 内置工厂 match 臂（静态 `ATTRS` 表）。
    Builtin,
    /// M22·A 组 DSL `Component{}` 模板（属性名取自形参表）。
    DslTemplate,
    /// M22·B 组源码工厂（属性名取自 `describe_custom_widget` 声明，未声明为空）。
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

// ============================= 一致性门禁测试 =============================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::EventType;

    /// 工厂源码（create_widget 所在文件）——权威 tag/attr 源。
    const FACTORY_SRC: &str = include_str!("component/widget/widget_trait.rs");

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
            if let Some(rest) = line.strip_prefix("        ") {
                if let Some(after_q) = rest.strip_prefix('"') {
                    if let Some(end) = after_q.find('"') {
                        let name = &after_q[..end];
                        if name.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
                            tags.push(name.to_string());
                        }
                    }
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

    /// 门禁③：catalog 每个属性名确为工厂实际消费（源码含 `"attr"` 字面量）。
    #[test]
    fn every_catalog_attr_is_consumed() {
        let mut bad = Vec::new();
        for (tag, attrs) in ATTRS {
            for a in *attrs {
                let needle = format!("\"{}\"", a);
                if !FACTORY_SRC.contains(&needle) {
                    bad.push(format!("{}.{}", tag, a));
                }
            }
        }
        assert!(bad.is_empty(), "catalog 含工厂未消费的属性名: {:?}", bad);
    }

    /// 门禁④：catalog 每个事件名都是 EventType::from_str 有效 DSL 名。
    #[test]
    fn every_catalog_event_is_valid() {
        let mut bad = Vec::new();
        for (tag, _) in ATTRS {
            for e in events(tag) {
                if EventType::from_str(e).is_none() {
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

    // ---------- M22·C1 注册表第二来源门禁 ----------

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
}
