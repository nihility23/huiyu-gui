//!  组 —— 自定义组件「源码实现通道」（对标 QML `QML_ELEMENT`）。
//!
//! 与 A 组 DSL 模板通道（[`crate::ui::component_registry`]）对称：A 组用 `.ui` 里的
//! `Component { name: "X" ... }` 声明模板、解析期扫描注册、布局前展开；B 组则由实现者
//! 用 Rust 实现 [`Widget`]（加一个零方法标记 trait [`CustomWidget`]），并经
//! [`register_custom_widget`] 把工厂函数登记进进程级注册表；工厂在
//! `create_widget_inner` 的 `_` 分支查表实例化（B2 收口），**不改 core 任何 match 臂**。
//!
//! 收口在外壳 [`crate::component::widget::widget_trait::create_widget`] 里既有统一处理，
//! 自定义组件因此**自动获得** `hidden: true` 显隐语义与 `id:` 回填（`set_dsl_id`，
//! 供 `with_widget_by_id` 通配命中）——以测试代替改造（B4 之 ①②）。
//!
//! 注册表形态与 A 组/主题系统（`theme.rs::THEME_REGISTRY`）同构：进程级
//! `RwLock<HashMap>`，注册与应用分离；锁纪律：取表读锁即返回拷贝的 `fn` 指针，
//! 不在持锁期间调用工厂。

use crate::component::widget::widget_trait::Widget;
use crate::ui::builder::parse_color;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::RwLock;

// ============================= B0 · 实现侧入口 =============================

/// 源码级自定义组件的**标记 trait**：零必填方法，约束 `Widget: supertrait`。
///
/// 不新造第二套 widget 抽象（避免 `Widget`/`CustomWidget` 双轨漂移）：实现者按 QML 心智
/// 只需 `impl Widget`（必填面仅 `render/set_position/set_size/get_position/get_size/
/// as_any/as_any_mut`，其余能力位均有默认实现），再补一行 `impl CustomWidget for T {}`
/// 即声明「本类型经 B 通道对外接入」。
///
/// 需要**逐帧动画**的实现者另覆写 [`Widget::wants_tick`] + [`Widget::tick`] 即可拿到
/// ~30fps 节拍（由 `LoadingTick` 驱动、返回 true 自动标脏重绘），无需改 core 任何
/// match 臂、也不走内置动画组件那条按具体类型 downcast 的专用链。
pub trait CustomWidget: Widget {}

// ============================= B1 · 工厂注册表 =============================

/// 工厂函数形态：与内置臂同一入参（组件节点、布局结果、DPI），构造失败返回 `None`。
pub type CustomWidgetFactory = fn(&Component, &LayoutResult, f32) -> Option<Box<dyn CustomWidget>>;

static CUSTOM_WIDGET_REGISTRY: Lazy<RwLock<HashMap<String, CustomWidgetFactory>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

/// 注册源码通道自定义组件工厂。规则与 DSL 通道一致（D3 内置优先）：
/// - 空名 / 内置 tag 与别名名：**拒绝注册** + warn，返回 `false`；
/// - 与 A 组同名 DSL 模板共存：允许登记但 warn「展开阶段 A 通道优先、本工厂不可达」；
/// - 同名重复注册 = 覆盖旧工厂 + warn，返回 `true`（覆盖仅发生在成功登记时）。
pub fn register_custom_widget(name: &str, factory: CustomWidgetFactory) -> bool {
    let name = name.trim();
    if name.is_empty() {
        tracing::warn!("register_custom_widget 拒绝空名称注册");
        return false;
    }
    if crate::ui::component_registry::is_builtin_tag(name)
        || crate::component::widget::widget_trait::widget_factory_for(name).is_some()
    {
        tracing::warn!(
            "'{}' 已由内置目录或域包构造工厂占用，拒绝覆盖注册（单表收口：域包内置 > B 通道用户扩展）",
            name
        );
        return false;
    }
    if crate::ui::component_registry::is_registered_custom(name) {
        tracing::warn!(
            "'{}' 已存在同名 DSL 组件模板（A 通道）；布局前展开阶段 A 通道优先，本工厂将不可达",
            name
        );
    }
    let overridden = {
        let mut map = CUSTOM_WIDGET_REGISTRY.write().unwrap();
        map.insert(name.to_string(), factory).is_some()
    };
    if overridden {
        tracing::warn!("自定义组件 '{}' 重复注册，已覆盖旧工厂", name);
    }
    overridden
}

/// 按 tag 查工厂（`create_widget_inner` 的 `_` 分支消费）。读锁即刻释放，不跨工厂调用持有。
pub fn lookup_custom_widget_factory(name: &str) -> Option<CustomWidgetFactory> {
    CUSTOM_WIDGET_REGISTRY.read().unwrap().get(name).copied()
}

/// 名字是否已由 B 通道注册（供诊断与 catalog 口径「内置臂 ∪ A 注册表 ∪ B 注册表」使用）。
pub fn is_registered_custom_widget(name: &str) -> bool {
    CUSTOM_WIDGET_REGISTRY.read().unwrap().contains_key(name)
}

/// 列出全部已注册的 B 通道组件名（排序，供设计器工具箱 / 文档自检）。
pub fn list_custom_widgets() -> Vec<String> {
    let mut names: Vec<String> = CUSTOM_WIDGET_REGISTRY.read().unwrap().keys().cloned().collect();
    names.sort();
    names
}

// ============================= C1 · 属性元数据附表 =============================

/// B 通道组件的属性名清单附表（供 catalog 第二来源消费：设计器工具箱/属性面板）。
///
/// 框架无从知道实现者工厂实际读了哪些静态属性（自读铁律），故「声明」是唯一可靠来源；
/// 未声明的条目属性表为空（仅进目录不出属性）。
static CUSTOM_WIDGET_META: Lazy<RwLock<HashMap<String, Vec<String>>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

/// 声明工厂实际读取的静态属性名清单（可选，建议调用以让设计器可见）。幂等：同名重复声明=覆盖。
pub fn describe_custom_widget(name: &str, attrs: &[&str]) {
    let name = name.trim();
    if name.is_empty() {
        return;
    }
    let list: Vec<String> = attrs.iter().map(|a| a.to_string()).collect();
    CUSTOM_WIDGET_META.write().unwrap().insert(name.to_string(), list);
}

/// 查 B 通道组件声明的属性名（未声明返回空 Vec）。
pub fn custom_widget_attrs(name: &str) -> Vec<String> {
    CUSTOM_WIDGET_META.read().unwrap().get(name).cloned().unwrap_or_default()
}

// ============================= B3 · 属性读取辅助（门面再导出） =============================
//
// 实现者自读静态属性的辅助函数全集经本门面一处取齐（与「统一门面」约定一致）：
// 定义在 `ui/builder.rs`（全仓库唯一实现，widget_trait 私有版语义与之对齐）。
// 注意：自定义组件的静态属性由实现者在工厂/构造里自读，框架**不做**通用 set_attr 兜底
// （ReadMe §11.3 铁律）——「写了属性不生效」先查工厂是否读取。

pub use crate::ui::builder::{
    get_attr_bool, get_attr_color, get_attr_color_style, get_attr_float, get_attr_string,
    get_attr_url,
};

// ============================= B4③ · 伪类属性读取门面 =============================
//
// 伪类在词法层就不是普通属性：`:hover`/`:pressed`/`:clicked`/`:active` 各被解析成
// `Component` 上一张**独立**的属性表（见 `tokenizer::Component`），框架把它们一路原样
// 交给工厂入参。内置组件在自己的 `render`/状态机里按具体类型自读（widget_trait 的私有
// `pseudo_color`），而应用侧自定义组件原先**没有任何公开入口**能取到这四张表——
// `get_attr_*` 只读主属性表，伪类声明于它是隐形状态。
//
// 本门面补齐「读」这一侧；「写」（状态跃变）不需要入口：悬停/按下/抬起已经
// [`Widget::on_mouse_hover`] / [`Widget::on_mouse_press`] / [`Widget::on_mouse_release`]
// 三钩子喂给实现者（B4③ 接线，驱动源在 registry 基座与 ScrollView/Tab 内容区）。
// 实现者的典型写法：钩子里记下跃变 → `render` 里 `if hovered { get_pseudo_color(c, "hover", "background-color") }`。
// 取色兼容 `AttrValue::Color`（`#rrggbb`）与 `AttrValue::String`（色名/带引号）双形态，
// 与内置私有版逐字对齐；静态属性由实现者自读、框架不兜底（ReadMe §11.3 铁律）同样适用于伪类。

/// 未知/拼错的伪类名兜底用的空表（免得把 `Option` 强加给每个调用点）。
static EMPTY_PSEUDO_ATTRS: Lazy<HashMap<String, AttrValue>> = Lazy::new(HashMap::new);

/// 取某伪类的属性表；`pseudo` 容忍带或不带前导 `:`（`"hover"` 与 `":hover"` 同）。
/// 合法名只有四个：`hover` / `pressed` / `clicked` / `active`；其余（含拼错）返回空表。
pub fn pseudo_attrs<'a>(component: &'a Component, pseudo: &str) -> &'a HashMap<String, AttrValue> {
    let key = pseudo.trim().trim_start_matches(':');
    match key {
        "hover" => &component.hover_attributes,
        "pressed" => &component.pressed_attributes,
        "clicked" => &component.clicked_attributes,
        "active" => &component.active_attributes,
        _ => &EMPTY_PSEUDO_ATTRS,
    }
}

/// 读伪类里的文本型取值（兼容 String/Color/Url/Template 写法，与 `get_attr_string` 同构）。
pub fn get_pseudo_string(component: &Component, pseudo: &str, key: &str) -> Option<String> {
    match pseudo_attrs(component, pseudo).get(key) {
        Some(AttrValue::String(s)) => Some(s.clone()),
        Some(AttrValue::Color(c)) => Some(c.clone()),
        Some(AttrValue::Url(u)) => Some(u.clone()),
        Some(AttrValue::Template(s)) => Some(s.clone()),
        Some(AttrValue::Interpolation(s)) => Some(format!("{{{{{}}}}}", s)),
        // 表达式与纯字段绑定同口径（伪类表不做绑定重放，取到的就是标记原文）
        Some(AttrValue::Expression(s)) => Some(format!("{{{{{}}}}}", s)),
        _ => None,
    }
}

/// 读伪类里的数值（`Number` 形态，单位后缀忽略）。
pub fn get_pseudo_float(component: &Component, pseudo: &str, key: &str) -> Option<f32> {
    match pseudo_attrs(component, pseudo).get(key) {
        Some(AttrValue::Number(v, _)) => Some(*v),
        _ => None,
    }
}

/// 读伪类里的布尔字面量。
pub fn get_pseudo_bool(component: &Component, pseudo: &str, key: &str) -> Option<bool> {
    match pseudo_attrs(component, pseudo).get(key) {
        Some(AttrValue::Bool(b)) => Some(*b),
        _ => None,
    }
}

/// 读伪类里的纯色：`#rrggbb` 与色名都能取到（与内置 `pseudo_color` + `parse_color` 同口径）。
pub fn get_pseudo_color(component: &Component, pseudo: &str, key: &str) -> Option<Color> {
    match pseudo_attrs(component, pseudo).get(key) {
        Some(AttrValue::Color(s)) | Some(AttrValue::String(s)) => parse_color(s),
        _ => None,
    }
}

/// 读伪类里的颜色样式（同时支持纯色与 `linear-gradient(...)`），供自绘组件直接拿来填色。
pub fn get_pseudo_color_style(
    component: &Component,
    pseudo: &str,
    key: &str,
) -> Option<huiyu_gui_ui::style::color_style::ColorStyle> {
    let raw = match pseudo_attrs(component, pseudo).get(key) {
        Some(AttrValue::Color(s)) | Some(AttrValue::String(s)) => Some(s.as_str()),
        _ => None,
    };
    raw.and_then(crate::ui::gradient_util::parse_color_style)
}

// ============================= 门禁单测 =============================

#[cfg(test)]
include!("../../core_tests/ui/custom_widget.rs");
