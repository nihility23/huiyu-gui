//! M22·A0/A1 组件模板注册表（自定义组件 DSL 声明式通道的最小骨架）。
//!
//! 对标 QML 的「目录里放一个 `MyThing.qml`、其它文件按名当类型用」：用户在 `.ui` 里写一个顶层
//! `Component { name: "MyThing" ... }` 块定义「组件模板」，本模块在**解析期**扫描并注册它，随后
//! 从布局树里摘除（使定义块本身不参与布局/构建）。使用处直接写 `MyThing { ... }`——真正的实例化
//! 展开（形参替换、克隆内联）归后续 A2/A3，本模块只提供「注册表 + 解析期扫描注册」两块底座。
//!
//! 形态与 API 形状刻意对齐 [`crate::theme`] 的命名主题体系：
//! - 进程级 `RwLock<HashMap>` 静态表（同 `THEME_REGISTRY`）；
//! - 注册函数返回「是否覆盖了同名条目」（覆盖即 `warn`，同「注册本身不改变当前生效项」哲学）；
//! - `extract_dsl_component_defs` 与 `theme::extract_dsl_themes` 同点、同形态，挂在两处既有解析链路
//!   （`builder::parse` 与 `parse_cache::parse_layout_cached`）的 `extract_dsl_themes` 之后。
//!
//! 已采纳的设计决策（D1–D6，取推荐值）：
//! - **D1 即扫即注**：解析期扫到即注册，使用处不区分定义先后文件顺序；额外保留 Rust 侧显式
//!   [`register_component_def`] 入口（供跨文件复用与组件库发布，二期用）。
//! - **D2 主名 `Component`**：不引入 `Widget`/`Define` 别名。
//! - **D3 内置 tag 不可覆盖**：`name` 命中 catalog 内置 tag/别名时忽略并 `warn`。
//! - **D4 形参声明即默认**：`Component` 块顶层属性（除 `name`）即形参名 + 默认值，收进
//!   [`ComponentDef::params`]；实例化时未传该属性则沿用默认（默认值消费归 A2/A3）。
//! - **D6 CST 无损**：本模块只操作解析产物 `Vec<Component>`，绝不触碰 tokenizer/ast——`Component`
//!   定义块在 `.ui` 文本层原样保留，设计器 diff-free 往返不受影响。

use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::RwLock;

/// 一个组件模板定义：模板根 `Component` + 形参默认值表。
///
/// `template` 为被摘出的 `Component { ... }` 块本身：其 `children` 是实例化时待内联展开的子树模板，
/// 其 `attributes` 承载形参默认值（`children`/`attributes` 的实际消费在 A2/A3）。
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentDef {
    /// 注册名（取自 `name` 属性，去空白）；即使用处所写的自定义 tag。
    pub name: String,
    /// 模板根组件（`Component { ... }` 块）。
    pub template: Component,
    /// 形参表：属性名 → 默认 [`AttrValue`]（D4「声明即默认」，不含 `name` 元键）。
    pub params: HashMap<String, AttrValue>,
}

/// 全局组件模板注册表：注册名 -> 模板定义。形态同 `theme::THEME_REGISTRY`。
static COMPONENT_REGISTRY: Lazy<RwLock<HashMap<String, ComponentDef>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

/// 注册（或覆盖）一个组件模板。返回 `true` 表示覆盖了同名既有定义（此时 `warn`）。
///
/// 与 [`lookup_component_def`] 分离——注册本身不触发任何布局/构建副作用（对齐 `register_theme`
/// 「注册与应用分离」哲学）。内置 tag 覆盖拦截在 [`extract_dsl_component_defs`] 侧做（DSL 入口）；
/// 本函数作为底层原语，供 Rust 侧显式注册复用。
pub fn register_component_def(def: ComponentDef) -> bool {
    let name = def.name.clone();
    let overridden = {
        let mut map = COMPONENT_REGISTRY.write().unwrap();
        map.insert(name.clone(), def).is_some()
    };
    overridden
}

/// 按名查询已注册模板的克隆；未命中返回 `None`。
pub fn lookup_component_def(name: &str) -> Option<ComponentDef> {
    COMPONENT_REGISTRY.read().unwrap().get(name).cloned()
}

/// 是否为已注册的自定义组件模板名（供后续 A2 展开判定）。
pub fn is_registered_custom(name: &str) -> bool {
    COMPONENT_REGISTRY.read().unwrap().contains_key(name)
}

/// 列出全部已注册模板名（供 catalog 第二来源 / 诊断）。
pub fn list_component_defs() -> Vec<String> {
    COMPONENT_REGISTRY.read().unwrap().keys().cloned().collect()
}

/// 清空注册表（仅供单测隔离使用；生产链路不调用）。
#[cfg(test)]
pub fn clear_component_defs() {
    COMPONENT_REGISTRY.write().unwrap().clear();
}

/// `Component` 定义块的元键（非形参）：注册名。后续如需 `extends` 等保留字在此扩展。
const META_KEYS: &[&str] = &["name"];

/// 扫描顶层组件，提取并注册其中的 `Component { name: "X" ... }` 块，并将其从组件列表中移除
/// （使定义块不会被当作普通 widget 参与布局/构建）。就地修改 `components`。
///
/// 一期口径（D1）：**只识别顶层定义**。嵌套在容器内的 `Component` 块不注册、不移除——留在树里
/// 交由下游按「未知标签」处理（工厂 `_` 分支），并在此处 `warn` 提示应移到顶层。
///
/// 内置 tag 覆盖拦截（D3）：定义名命中 catalog 内置 tag/别名时忽略该块（仍移除，避免其进入布局
/// 产生鬼影节点）并 `warn`。
pub fn extract_dsl_component_defs(components: &mut Vec<Component>) {
    // 1) 摘除并注册顶层 Component 块（形态照搬 theme::extract_dsl_themes 的 while+remove 不推进 i）。
    let mut i = 0;
    while i < components.len() {
        if components[i].tag == "Component" {
            let comp = components.remove(i);
            match def_name(&comp) {
                Some(name) => {
                    if is_builtin_tag(&name) {
                        tracing::warn!(
                            "M22 A1: 组件模板名 '{}' 与内置/保留组件名冲突（内置 tag、别名，或 Menu/SplitterPanel 等父容器消费的保留结构标签），内置优先、自定义定义被忽略（如需换肤请改用 Theme 主题；如需自定义请换个不冲突的名字）。",
                            name
                        );
                    } else {
                        let params = comp
                            .attributes
                            .iter()
                            .filter(|(k, _)| !META_KEYS.contains(&k.as_str()))
                            .map(|(k, v)| (k.clone(), v.clone()))
                            .collect();
                        let def = ComponentDef { name: name.clone(), template: comp, params };
                        let overridden = register_component_def(def);
                        if overridden {
                            tracing::warn!("M22 A1: 组件模板 '{}' 重复注册，后者已覆盖前者。", name);
                        } else {
                            tracing::debug!("M22 A1: 已注册 DSL 组件模板: {}", name);
                        }
                    }
                }
                None => {
                    tracing::warn!("M22 A1: DSL Component 定义块缺少 name 属性，已忽略（不进注册表、也不进布局）。");
                }
            }
            // 移除后不推进 i，继续检查同一位置的新元素。
        } else {
            i += 1;
        }
    }

    // 2) 顶层已无 Component；仍在树里的 Component 块必是嵌套定义 → 按未知标签处理，此处仅告警。
    warn_nested_defs(components);
}

/// 递归扫描剩余子树，对嵌套的 `Component` 定义块发出去重告警（一期不注册、不移除）。
fn warn_nested_defs(components: &[Component]) {
    for c in components {
        if c.tag == "Component" {
            let name = def_name(c).unwrap_or_else(|| "<无名>".to_string());
            tracing::warn!(
                "M22 A1: 组件定义 'Component{{name:\"{}\"}}' 嵌套在容器内，一期只识别顶层定义；\
                 该块按未知标签处理（不进注册表、不参与实例化），请将其移到 .ui 顶层。",
                name
            );
        }
        warn_nested_defs(&c.children);
    }
}

/// 读取 `Component` 块的注册名（`name` 属性，须为非空字符串）。
fn def_name(comp: &Component) -> Option<String> {
    match comp.attributes.get("name") {
        Some(AttrValue::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        _ => None,
    }
}

/// 判定一个名字是否为内置组件 tag / 别名 / 保留结构标签（D3「内置 tag 不可覆盖」+ 命名冲突守卫）。
///
/// 权威源为 [`crate::catalog`]：主名进 `ATTRS`，别名进 `ALIASES`，父容器就地消费的结构/元标签进
/// `RESERVED_TAGS`。自定义名不在三者内。纳入 `RESERVED_TAGS` 是为堵漏：`Menu/MenuItem/SplitterPanel`
/// 等结构子标签不可创建独立 widget、不在 ATTRS，若不拦截，自定义组件占用同名会在展开阶段劫持父容器子节点。
/// A 通道（[`extract_dsl_component_defs`]）与 B 通道（`register_custom_widget`）都调本函数，一处收口。
pub(crate) fn is_builtin_tag(name: &str) -> bool {
    if crate::catalog::registered_tags().contains(name) {
        return true;
    }
    if crate::catalog::is_reserved_tag(name) {
        return true;
    }
    crate::catalog::ALIASES.iter().any(|(alias, _)| *alias == name)
}

// register_component_def 的覆盖告警由调用方（extract_dsl_component_defs / Rust 侧显式注册）
// 按已知 name 自行记录，本底层原语只回报「是否覆盖」，不重复持锁读名。

// ============================= A2/A3/A4 实例化展开 =============================

/// 递归展开深度上限（防自定义组件互相引用成环，参照 `include.rs` 的深度/循环防护）。
const MAX_EXPAND_DEPTH: usize = 64;

/// 实例化前的模板展开：把命中注册表的自定义 tag 就地替换为其模板定义体的**克隆内联子树**（A2）。
///
/// 语义对标 `Include`：使用点 `X { ... }` 被展开为定义体子树，形参以 `{{slot}}` 就地替换为实参（A3），
/// 实例树内每个节点换发全新 id（A4）。**必须在 `locate()` 之前调用**——展开产物全是普通内置组件子树，
/// 于是布局/事件/绑定/增量渲染/`update_region` 全套既有机制零改动即识别自定义组件（本章风险控制核心）。
///
/// 未命中注册表的 tag 原样保留（内置组件或将被 A6 按未知标签告警）。就地修改 `components`。
pub fn expand_custom_components(components: &mut Vec<Component>) {
    expand_siblings(components, 0);
}

/// 对一层兄弟节点做展开：自定义 tag → 实例化替换；普通节点 → 递归其 children。`depth` 为已递归层数。
fn expand_siblings(siblings: &mut Vec<Component>, depth: usize) {
    if depth > MAX_EXPAND_DEPTH {
        tracing::warn!(
            "M22 A2: 自定义组件展开深度超过 {}，疑似循环引用（模板相互直接引用），停止展开剩余层级。",
            MAX_EXPAND_DEPTH
        );
        return;
    }
    // take 出所有权避免边遍历边改借用；重建 out 后回填。
    let input = std::mem::take(siblings);
    let mut out = Vec::with_capacity(input.len());
    for node in input {
        if let Some(def) = lookup_component_def(&node.tag) {
            if let Some(root) = instantiate(&def, &node, depth + 1) {
                out.push(root);
            }
            // 空模板（instantiate 返回 None）：丢弃该使用节点，已在内部 warn。
        } else {
            let mut n = node;
            expand_siblings(&mut n.children, depth + 1);
            out.push(n);
        }
    }
    *siblings = out;
}

/// 按定义与使用处合成一个实例根：形参实参合并 → 克隆定义体并替换 `{{slot}}` → 归一单根 →
/// 透传使用处非形参属性 → 递归展开嵌套自定义 → 整树换发新 id。
fn instantiate(def: &ComponentDef, usage: &Component, depth: usize) -> Option<Component> {
    if def.template.children.is_empty() {
        tracing::warn!("M22 A2: 组件模板 '{}' 定义体为空，使用处已跳过。", def.name);
        return None;
    }

    // 1) 形参实参合成：以默认值为底，使用处对**已声明形参键**的赋值覆盖之；
    //    非形参键（width/height/id/@event 等）收集为透传，稍后落到实例根。
    let mut params = def.params.clone();
    let mut passthrough: Vec<(String, AttrValue)> = Vec::new();
    for (k, v) in &usage.attributes {
        if params.contains_key(k.as_str()) {
            params.insert(k.clone(), v.clone());
        } else {
            passthrough.push((k.clone(), v.clone()));
        }
    }

    // 2) 克隆定义体，逐节点做形参替换（此时沿用模板旧 id，末尾统一换发）。
    let built: Vec<Component> = def
        .template
        .children
        .iter()
        .map(|c| build_instance(c, &params))
        .collect();

    // 3) 归一到单根：恰 1 个子节点 → 直接用作根（对标 QML 单根组件）；多个 → 包一层 VLayout 承载
    //   （默认 match_parent 占满槽位，可被使用处透传的 width/height 覆盖）。
    let mut root = if built.len() == 1 {
        built.into_iter().next().unwrap()
    } else {
        let mut wrap = Component::new("VLayout".to_string());
        wrap.attributes.insert("width".to_string(), AttrValue::MatchParent);
        wrap.attributes.insert("height".to_string(), AttrValue::MatchParent);
        wrap.children = built;
        wrap
    };

    // 4) 透传使用处的非形参属性到实例根（令实例继承使用点写定的尺寸/定位/id/事件）。
    for (k, v) in passthrough {
        root.attributes.insert(k, v);
    }

    // 5) 把实例根也纳入递归展开：这样「模板单根本身又是自定义 tag」的复合情形能继续解析
    //   （expand_siblings 会对 holder[0].tag 再查注册表），同时展开子树内嵌套的自定义 tag。
    //   末尾统一给整棵最终实例树换发全新 id（A4）；两次展开因走原子计数器，id 集合必不相交。
    let mut holder = vec![root];
    expand_siblings(&mut holder, depth);
    let mut root = holder.remove(0);
    root.assign_new_ids();
    Some(root)
}

/// 递归克隆模板子节点并就地替换属性值里的形参引用（`{{slot}}`），子树同步处理。
fn build_instance(src: &Component, params: &HashMap<String, AttrValue>) -> Component {
    let mut c = src.clone();
    substitute_attrs(&mut c.attributes, params);
    substitute_attrs(&mut c.hover_attributes, params);
    substitute_attrs(&mut c.clicked_attributes, params);
    substitute_attrs(&mut c.pressed_attributes, params);
    substitute_attrs(&mut c.active_attributes, params);
    c.children = c.children.iter().map(|ch| build_instance(ch, params)).collect();
    c
}

/// 对一张属性表逐值做形参替换：整值 `{{slot}}`（Interpolation）命中形参则整体换成实参值；
/// 反引号模板（Template）内逐 `{{token}}` 文本替换。**未命中形参的 `{{field}}` 原样保留**，
/// 交运行期 View 字段绑定兜底（两级查找：形参优先、View 字段兜底）。
fn substitute_attrs(map: &mut HashMap<String, AttrValue>, params: &HashMap<String, AttrValue>) {
    for (_k, v) in map.iter_mut() {
        if let AttrValue::Interpolation(name) = v {
            if let Some(pv) = params.get(name.as_str()) {
                *v = pv.clone();
                continue;
            }
        }
        if let AttrValue::Template(t) = v {
            if t.contains("{{") {
                let replaced = substitute_template_text(t, params);
                *v = if replaced.contains("{{") {
                    AttrValue::Template(replaced)
                } else {
                    AttrValue::String(replaced)
                };
            }
        }
    }
}

/// 模板串文本替换：命中形参且其实参可折为文本者内联；实参为运行期绑定（Interpolation/Template）
/// 或未命中形参者，原样保留 `{{...}}` 标记交运行期处理。
fn substitute_template_text(t: &str, params: &HashMap<String, AttrValue>) -> String {
    let b = t.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    while i < b.len() {
        if i + 1 < b.len() && b[i] == b'{' && b[i + 1] == b'{' {
            match t[i + 2..].find("}}") {
                Some(rel) => {
                    let key = t[i + 2..i + 2 + rel].trim();
                    let span = &t[i..i + 2 + rel + 2]; // 原始 {{key}} 片段
                    match params.get(key).and_then(|pv| param_to_text(pv)) {
                        Some(txt) => out.push_str(&txt),
                        None => out.push_str(span), // 非形参 或 形参为运行期绑定：原样保留
                    }
                    i = i + 2 + rel + 2;
                }
                None => {
                    out.push('{');
                    i += 1;
                }
            }
        } else {
            let c = t[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// 把形参实参折成纯文本（供内联进模板串）；运行期绑定态（Interpolation/Template）等返回 `None`。
fn param_to_text(v: &AttrValue) -> Option<String> {
    match v {
        AttrValue::String(s) => Some(s.clone()),
        AttrValue::Color(c) => Some(c.clone()),
        AttrValue::Url(u) => Some(u.clone()),
        AttrValue::Number(n, unit) => Some(format!("{}{}", n, unit.clone().unwrap_or_default())),
        AttrValue::Bool(b) => Some(if *b { "true" } else { "false" }.to_string()),
        _ => None,
    }
}

// ============================= 门禁单测 =============================

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    /// 收集一棵布局树里出现的全部节点名（tag）。
    fn collect_layout_names(results: &[huiyu_gui_ui::tree::locate::LayoutResult], out: &mut Vec<String>) {
        for r in results {
            out.push(r.name.clone());
            collect_layout_names(&r.children, out);
        }
    }

    /// 门禁①：注册表命中——解析期扫到顶层 Component 后，按名可查回模板与形参默认值。
    #[test]
    fn registry_hit_after_extract() {
        let mut top = parse_layout(
            r#"Component { name: "M22HitScore"; text: "总分"; max-score: 100 }"#,
        );
        extract_dsl_component_defs(&mut top);

        let def = lookup_component_def("M22HitScore").expect("顶层 Component 应被注册命中");
        assert_eq!(def.name, "M22HitScore");
        assert!(matches!(def.params.get("text"), Some(AttrValue::String(s)) if s == "总分"));
        assert!(matches!(def.params.get("max-score"), Some(AttrValue::Number(n, _)) if (*n - 100.0).abs() < 1e-6));
        // name 元键不进形参表
        assert!(!def.params.contains_key("name"));
    }

    /// 门禁②：Component 块不进入 locate 布局——提取后只剩 Window，布局树里没有名为 Component 的节点。
    #[test]
    fn component_block_excluded_from_layout() {
        let mut top = parse_layout(r#"Component { name: "M22NoLayout"; Label { text: "hi" } }"#);
        let mut win = parse_layout(r#"Window { title: "T"; Label { text: "body" } }"#);
        top.append(&mut win);
        extract_dsl_component_defs(&mut top);

        // 顶层定义已被摘除，只剩 Window。
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].tag, "Window");

        let layouts = huiyu_gui_ui::tree::locate::locate(&top);
        let mut names = Vec::new();
        collect_layout_names(&layouts, &mut names);
        assert!(
            !names.iter().any(|n| n == "Component"),
            "Component 定义块不应进入布局，实际节点名: {:?}",
            names
        );
    }

    /// 门禁③：嵌套在容器内的定义按未知标签处理——不注册、且仍留在树里（交下游工厂消化），并触发告警分支。
    #[test]
    fn nested_definition_treated_as_unknown_tag() {
        let mut top = parse_layout(
            r#"VLayout { Component { name: "M22Nested"; Label { text: "x" } } }"#,
        );
        extract_dsl_component_defs(&mut top);

        // 嵌套定义不进注册表。
        assert!(lookup_component_def("M22Nested").is_none(), "嵌套 Component 不应被注册");

        // 仍留在 VLayout 的 children 里（后续由工厂 `_` 分支按未知标签处理）。
        let vlayout = &top[0];
        assert_eq!(vlayout.tag, "VLayout");
        assert!(
            vlayout.children.iter().any(|c| c.tag == "Component"),
            "嵌套 Component 块应保留在树中而非被静默删除"
        );
    }

    /// 门禁④：同名重复注册覆盖 + 返回 overridden=true。
    #[test]
    fn duplicate_registration_overrides() {
        let mk = |text: &str| ComponentDef {
            name: "M22Dup".to_string(),
            template: Component::new("Component".to_string()),
            params: HashMap::from([("text".to_string(), AttrValue::String(text.to_string()))]),
        };
        // 首次注册：不应报告覆盖。
        assert!(!register_component_def(mk("第一次")), "首次注册不应是覆盖");
        let first = lookup_component_def("M22Dup").unwrap();
        assert!(matches!(first.params.get("text"), Some(AttrValue::String(s)) if s == "第一次"));

        // 二次同名注册：应报告覆盖且新值生效。
        assert!(register_component_def(mk("第二次")), "同名重复注册应报告覆盖");
        let second = lookup_component_def("M22Dup").unwrap();
        assert!(matches!(second.params.get("text"), Some(AttrValue::String(s)) if s == "第二次"));
    }

    /// 门禁⑤（D3）：内置 tag 名不可覆盖——`name` 命中内置组件时忽略自定义定义，不注册。
    #[test]
    fn builtin_tag_cannot_be_overridden() {
        let mut top = parse_layout(r#"Component { name: "Button"; text: "劫持" }"#);
        extract_dsl_component_defs(&mut top);
        assert!(lookup_component_def("Button").is_none(), "内置 tag 名不应被注册为自定义模板");
        // 定义块仍被摘出顶层，避免鬼影节点进布局。
        assert!(top.iter().all(|c| c.tag != "Component"));
    }

    // ---------- A2/A3/A4 展开相关辅助与用例 ----------

    /// 先提取注册顶层定义（不展开），断言命中。返回时注册表已持有该模板。
    fn register_def(ui: &str, name: &str) {
        let mut top = parse_layout(ui);
        extract_dsl_component_defs(&mut top);
        assert!(lookup_component_def(name).is_some(), "注册失败: {}", name);
    }

    /// 解析一段使用处 DSL，走与主链路同口径的 extract+expand，返回展开后的顶层树。
    fn expand_usage(ui: &str) -> Vec<Component> {
        let mut top = parse_layout(ui);
        extract_dsl_component_defs(&mut top);
        expand_custom_components(&mut top);
        top
    }

    /// 递归收集一棵树里所有组件 id。
    fn collect_ids(components: &[Component], out: &mut Vec<u64>) {
        for c in components {
            out.push(c.id);
            collect_ids(&c.children, out);
        }
    }

    /// 在子节点中按 tag 找第一个。
    fn find_child<'a>(comp: &'a Component, tag: &str) -> Option<&'a Component> {
        if comp.tag == tag {
            return Some(comp);
        }
        for ch in &comp.children {
            if let Some(f) = find_child(ch, tag) {
                return Some(f);
            }
        }
        None
    }

    /// 门禁⑥（A2）：单根模板展开为定义体子树；形参实参覆盖与默认值均生效。
    #[test]
    fn expand_single_root_and_params() {
        register_def(
            r#"Component { name: "M22ExCard"; title: "默认"; Label { text: {{title}} } }"#,
            "M22ExCard",
        );
        // 使用处传形参 → 覆盖默认。
        let out = expand_usage(r#"M22ExCard { title: "心电图" }"#);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].tag, "Label", "单根模板应直接内联为定义体根");
        assert!(
            matches!(out[0].attributes.get("text"), Some(AttrValue::String(s)) if s == "心电图"),
            "使用处形参应覆盖默认值"
        );

        // 使用处不传 → 用声明即默认。
        let d = expand_usage(r#"M22ExCard {}"#);
        assert!(
            matches!(d[0].attributes.get("text"), Some(AttrValue::String(s)) if s == "默认"),
            "未传形参应用默认值"
        );
    }

    /// 门禁⑦（A2/A4）：使用处非形参属性（id/width）透传到实例根，供 widget 注册/布局定位。
    #[test]
    fn expand_passthrough_layout_attrs() {
        register_def(
            r#"Component { name: "M22ExCard"; title: "默认"; Label { text: {{title}} } }"#,
            "M22ExCard",
        );
        let out = expand_usage(r#"M22ExCard { title: "T"; id: "card1"; width: 200px }"#);
        assert_eq!(out[0].tag, "Label");
        assert!(
            matches!(out[0].attributes.get("id"), Some(AttrValue::String(s)) if s == "card1"),
            "id 应透传到实例根"
        );
        assert!(
            matches!(out[0].attributes.get("width"), Some(AttrValue::Number(n, _)) if (*n - 200.0).abs() < 1e-6),
            "width 应透传到实例根"
        );
    }

    /// 门禁⑧（A3）：形参收到运行期绑定（`{{field}}`）时保留为 Interpolation；非形参 `{{slot}}` 原样留。
    #[test]
    fn expand_runtime_binding_preserved() {
        register_def(
            r#"Component { name: "M22ExBind"; title: "d"; Label { text: {{title}} } }"#,
            "M22ExBind",
        );
        // 形参实参本身是个运行期绑定→展开后仍为 Interpolation，交 View 字段驱动。
        let out = expand_usage(r#"M22ExBind { title: {{username}} }"#);
        assert_eq!(out[0].tag, "Label");
        assert!(
            matches!(out[0].attributes.get("text"), Some(AttrValue::Interpolation(f)) if f == "username"),
            "形参收到运行期绑定时应保留为 Interpolation"
        );
    }

    /// 门禁⑨（A2）：多根定义包一层 VLayout；模板内非形参 `{{score}}` 原样保留交运行期。
    #[test]
    fn expand_multi_root_wraps_vlayout() {
        register_def(
            r#"Component { name: "M22ExMix"; title: "d"; Label { text: {{title}} } Badge { value: {{score}} } }"#,
            "M22ExMix",
        );
        let out = expand_usage(r#"M22ExMix { title: "甲" }"#);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].tag, "VLayout", "多根定义应被包裹为单层 VLayout");
        assert_eq!(out[0].children.len(), 2);
        let label = find_child(&out[0], "Label").expect("应含 Label");
        assert!(matches!(label.attributes.get("text"), Some(AttrValue::String(s)) if s == "甲"));
        let badge = find_child(&out[0], "Badge").expect("应含 Badge");
        assert!(
            matches!(badge.attributes.get("value"), Some(AttrValue::Interpolation(f)) if f == "score"),
            "非形参 {{score}} 应原样保留为运行期绑定"
        );
    }

    /// 门禁⑩（A2）：模板单根本身又是自定义 tag 时能继续解析（复合）。
    #[test]
    fn expand_nested_custom_composition() {
        register_def(r#"Component { name: "M22ExLeaf"; Label { text: "leaf" } }"#, "M22ExLeaf");
        register_def(r#"Component { name: "M22ExMid"; M22ExLeaf {} }"#, "M22ExMid");
        let out = expand_usage(r#"M22ExMid {}"#);
        assert_eq!(out[0].tag, "Label", "Mid → Leaf → Label 应逐层展开至内置根");
        assert!(matches!(out[0].attributes.get("text"), Some(AttrValue::String(s)) if s == "leaf"));
    }

    /// 门禁⑪（A4）：同一模板两次展开的实例树 id 集合不相交。
    #[test]
    fn expand_two_instances_disjoint_ids() {
        register_def(
            r#"Component { name: "M22ExCard"; title: "默认"; Label { text: {{title}} } }"#,
            "M22ExCard",
        );
        let a = expand_usage(r#"M22ExCard { title: "1" }"#);
        let b = expand_usage(r#"M22ExCard { title: "2" }"#);
        let mut ia = Vec::new();
        collect_ids(&a, &mut ia);
        let mut ib = Vec::new();
        collect_ids(&b, &mut ib);
        assert!(!ia.is_empty() && !ib.is_empty());
        assert!(
            ia.iter().all(|x| !ib.contains(x)),
            "两次展开的实例 id 必须不相交，实际 a={:?} b={:?}",
            ia,
            ib
        );
    }

    /// 门禁⑫（A2 循环防护）：模板直接引用自身时，深度守卫应截断、不栈溢出。
    #[test]
    fn expand_self_reference_cycle_guard() {
        register_def(r#"Component { name: "M22ExSelf"; M22ExSelf {} }"#, "M22ExSelf");
        // 不崩即证明深度守卫生效（递归被截断）。
        let out = expand_usage(r#"M22ExSelf {}"#);
        assert_eq!(out.len(), 1, "自引用展开应被深度守卫截断而非无限增长");
    }

    /// 门禁⑬（A3 回调形参）：模板内 `@event` 属性同样参与形参替换——handler 名可由
    /// 使用处实参注入（对标 QML `onXxx` 赋值），多实例各接各的 View 回调。
    #[test]
    fn expand_callback_param_substitution() {
        register_def(
            r#"Component { name: "M22ExCb"; onTap: ""; Button { @click: {{onTap}} } }"#,
            "M22ExCb",
        );
        // 使用处传 handler 名 → @click 字面替换为字符串（绑定采集按普通 handler 注册）。
        let out = expand_usage(r#"M22ExCb { onTap: "score_up" }"#);
        assert_eq!(out[0].tag, "Button");
        assert!(
            matches!(out[0].attributes.get("@click"), Some(AttrValue::String(h)) if h == "score_up"),
            "回调形参的 handler 名应被替换进 @click"
        );
        // 未传 → 落默认空串（空 handler 名命不中任何 #[callback] 方法，等效未接线）。
        let d = expand_usage(r#"M22ExCb {}"#);
        assert!(
            matches!(d[0].attributes.get("@click"), Some(AttrValue::String(h)) if h.is_empty()),
            "回调形参未传实参时应落声明即默认"
        );
    }

    /// 门禁⑭（A3 透传）：使用处写的 `@event` 属非形参属性，与 id/width 一同透传到实例根
    /// （组件整体级 `@click: "handler"` 与直接写在根元素上等效）。
    #[test]
    fn expand_usage_event_passthrough_to_root() {
        register_def(
            r#"Component { name: "M22ExEvt"; Button { text: "inner" } }"#,
            "M22ExEvt",
        );
        let out = expand_usage(r#"M22ExEvt { id: "card9"; @click: "on_card" }"#);
        assert_eq!(out[0].tag, "Button");
        assert!(
            matches!(out[0].attributes.get("@click"), Some(AttrValue::String(h)) if h == "on_card"),
            "使用处 @click 应透传到实例根"
        );
        assert!(
            matches!(out[0].attributes.get("id"), Some(AttrValue::String(s)) if s == "card9"),
            "id 应与 @event 一并透传"
        );
    }
}
