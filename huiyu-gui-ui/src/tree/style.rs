//! `Style` 样式块选择器与层叠引擎（M34·T1 / T2）。
//!
//! 金标基线：`huiyu-gui/documents/zh/style.md` 的「T2 层叠与优先级」与「金标 20 例」表。
//! 本模块只做**纯树变换**，不碰 widget / 主题 / 全局状态；运行期样式表注册与换肤重放见
//! `huiyu-gui-core/src/ui/style_sheet.rs`。
//!
//! 语法（四类选择器：tag / `.class` / `#id` / 后代）：
//!
//! ```qml
//! Style { selector: "Button.primary" background-color: "#409EFF" color: "#ffffff" }
//! VLayout { class: "card" Button { class: "primary" text: "保存" } }
//! ```
//!
//! 优先级：`inline > #id > .class > tag > theme`；三元组 `(id, class, tag)` 大者胜，同层后者胜。

use std::collections::HashMap;

use super::tokenizer::{AttrValue, Component};

/// `Style` 块允许下发的常规样式属性。**仅视觉属性**：布局/数据/事件属性一律不得写进 Style。
pub const STYLE_PROPS: &[&str] = &[
    "background-color", "color", "font-size", "font-family", "font-weight",
    "border-width", "border-color", "border-radius", "opacity", "padding", "margin",
    "colors", "tint", "box-shadow",
    // Code 组件当前行/选区/行号槽与语法配色：随换肤走 token 重放，避免停在首帧静态色
    "current-line-color", "selection-color", "gutter-background-color", "gutter-color",
    "keyword-color", "string-color", "comment-color", "number-color", "type-color", "func-color",
    // Dialog 内置按钮栏样式（advice §25）：Style class 可直接定制确定/取消按钮色与尺寸，
    // 业务层不必再 `show-buttons: false` 手拼 HLayout + Button。
    "confirm-color", "cancel-color", "button-width", "button-font-size",
];

/// 伪类**属性**（不是伪类选择器；选择器仍只做 tag / .class / #id / 后代四类）。
/// 每项为 `(Style 属性名, 伪类桶, 组件伪类表内的键, 运行期 set_attr 键)`。
/// 用途：换肤时把 `:hover` / `:active` 等强调色随皮肤分组一并切换，不重建 widget。
pub const PSEUDO_STYLE_PROPS: &[(&str, &str, &str, &str)] = &[
    ("hover-background-color", "hover", "background-color", "hover-bg-color"),
    ("hover-color", "hover", "color", "hover-text-color"),
    ("hover-border-color", "hover", "border-color", "hover-border-color"),
    ("pressed-background-color", "pressed", "background-color", "pressed-bg-color"),
    ("pressed-color", "pressed", "color", "pressed-text-color"),
    ("pressed-border-color", "pressed", "border-color", "pressed-border-color"),
    ("clicked-background-color", "clicked", "background-color", "clicked-bg-color"),
    ("clicked-color", "clicked", "color", "clicked-text-color"),
    ("clicked-border-color", "clicked", "border-color", "clicked-border-color"),
    ("active-background-color", "active", "background-color", "active-bg-color"),
    ("active-color", "active", "color", "active-text-color"),
    ("active-border-color", "active", "border-color", "active-border-color"),
];

/// `Style` 块允许下发的全部属性（常规 + 伪类属性）。
/// 与 [`STYLE_PROPS`] + [`PSEUDO_STYLE_PROPS`] 的首项必须逐项一致，由 `all_style_props_match_sources` 门禁钉住。
pub const ALL_STYLE_PROPS: &[&str] = &[
    "background-color", "color", "font-size", "font-family", "font-weight",
    "border-width", "border-color", "border-radius", "opacity", "padding", "margin",
    "colors", "tint", "box-shadow",
    "current-line-color", "selection-color", "gutter-background-color", "gutter-color",
    "keyword-color", "string-color", "comment-color", "number-color", "type-color", "func-color",
    "confirm-color", "cancel-color", "button-width", "button-font-size",
    "hover-background-color", "hover-color", "hover-border-color",
    "pressed-background-color", "pressed-color", "pressed-border-color",
    "clicked-background-color", "clicked-color", "clicked-border-color",
    "active-background-color", "active-color", "active-border-color",
];

/// 把 `Style` 属性名映射到运行期 `set_widget_attr` 的键；常规属性原样返回。
pub fn widget_attr_for_style_prop(prop: &str) -> &str {
    PSEUDO_STYLE_PROPS
        .iter()
        .find(|(style_key, _, _, _)| *style_key == prop)
        .map(|(_, _, _, widget_key)| *widget_key)
        .unwrap_or(prop)
}

/// 运行期样式 token 表：`var(--name)` 的取值来源，由宿主（皮肤色板）注册。
pub type StyleTokens = HashMap<String, String>;

/// 解析 `var(--token)` 引用，返回 token 名（不含 `--`）。
pub fn parse_token_ref(s: &str) -> Option<&str> {
    let inner = s.trim().strip_prefix("var(")?.strip_suffix(')')?.trim();
    let name = inner.strip_prefix("--")?;
    if name.is_empty()
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    Some(name)
}

/// 把字符串中出现的每一处 `var(--token)` 展开为 token 表里的实际值；未命中时原样保留。
///
/// 除纯 token / 逗号色表外，还要覆盖 `linear-gradient(to right, #F56C6C, var(--primary))`
/// 这类「token 嵌在复合颜色串内部」的写法（button.ui 渐变边框即此形态）。
pub fn expand_token_refs(s: &str, tokens: &StyleTokens) -> String {
    if !s.contains("var(--") {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find("var(--") {
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        // 从 `var(--` 起找到第一个 `)`，解析 token 名并查表。
        let Some(end) = after.find(')') else {
            out.push_str(after);
            rest = "";
            break;
        };
        let expr = &after[..=end];
        if let Some(name) = parse_token_ref(expr)
            && let Some(value) = tokens.get(name)
        {
            out.push_str(value);
        } else {
            out.push_str(expr);
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// 把 `AttrValue` 中的 `var(--token)` 展开为 token 表里的实际值；未命中时原样保留。
pub fn resolve_style_value(v: &AttrValue, tokens: &StyleTokens) -> AttrValue {
    let replace = |s: &str| -> Option<AttrValue> {
        let name = parse_token_ref(s)?;
        let resolved = tokens.get(name)?;
        Some(if resolved.starts_with('#') {
            AttrValue::Color(resolved.clone())
        } else {
            AttrValue::String(resolved.clone())
        })
    };
    match v {
        AttrValue::String(s) => {
            if let Some(resolved) = replace(s) {
                return resolved;
            }
            if s.contains("var(--") {
                // Chart 的 colors 逗号色表：逐项展开并 trim，保持既有紧凑格式；
                // linear-gradient(...) 等复合颜色串则逐处展开并保留原始空白。
                if s.contains(',') && !s.contains("gradient(") {
                    let parts: Vec<String> = s
                        .split(',')
                        .map(|p| {
                            let p = p.trim();
                            replace(p).map(|v| attr_value_repr(&v)).unwrap_or_else(|| expand_token_refs(p, tokens))
                        })
                        .collect();
                    return AttrValue::String(parts.join(","));
                }
                return AttrValue::String(expand_token_refs(s, tokens));
            }
        }
        AttrValue::Border(w, style, color) => {
            if let Some(resolved) = replace(&attr_value_repr(color)) {
                return AttrValue::Border(w.clone(), style.clone(), Box::new(resolved));
            }
            let expanded = expand_token_refs(&attr_value_repr(color), tokens);
            if expanded != attr_value_repr(color) {
                return AttrValue::Border(
                    w.clone(),
                    style.clone(),
                    Box::new(if expanded.starts_with('#') {
                        AttrValue::Color(expanded)
                    } else {
                        AttrValue::String(expanded)
                    }),
                );
            }
        }
        _ => {}
    }
    v.clone()
}

/// 仅展开组件树上 inline 样式属性里的 `var(--token)`（含伪类属性桶），不增删任何键。
///
/// `apply_to_tree` 在没有 `Style` 块时早退；但业务 `.ui` 仍可能直接在 inline 写
/// `background-color: "var(--primary)"` 这类 token（如 `path_animation.ui` 的移动块按钮）。
/// 若跳过展开，控件收到字面量 `var(--primary)` 会解析颜色失败、落到默认白底白字。
/// 本函数只做就地展开，不碰快照、不删除未命中的键，故对 Repeater 展开出的动态节点同样安全。
pub fn expand_inline_style_tokens(components: &mut [Component], tokens: &StyleTokens) {
    if tokens.is_empty() {
        return;
    }
    for comp in components {
        for key in STYLE_PROPS {
            if let Some(v) = comp.attributes.get(*key) {
                let resolved = resolve_style_value(v, tokens);
                comp.attributes.insert((*key).to_string(), resolved);
            }
        }
        for (_, bucket, inner, _) in PSEUDO_STYLE_PROPS {
            let map = pseudo_map_mut(comp, bucket);
            if let Some(v) = map.get(*inner) {
                let resolved = resolve_style_value(v, tokens);
                map.insert((*inner).to_string(), resolved);
            }
        }
        expand_inline_style_tokens(&mut comp.children, tokens);
    }
}

/// 把已按新皮肤烘好的组件模板属性同步到活模板（保留 `text` / `id` / `@click` 等非样式字段）。
/// 持有自绘模板的 widget（Table 列/行模板、Popup 内容模板等）共用此函数，避免逐组件重放特例。
pub fn sync_baked_styles(live: &mut [Component], styled: &[Component]) {
    for (l, s) in live.iter_mut().zip(styled.iter()) {
        for key in STYLE_PROPS {
            if let Some(v) = s.attributes.get(*key) {
                l.attributes.insert((*key).to_string(), v.clone());
            } else {
                l.attributes.remove(*key);
            }
        }
        for (_, bucket, inner, _) in PSEUDO_STYLE_PROPS {
            let (src, dst) = match *bucket {
                "hover" => (&s.hover_attributes, &mut l.hover_attributes),
                "clicked" => (&s.clicked_attributes, &mut l.clicked_attributes),
                "pressed" => (&s.pressed_attributes, &mut l.pressed_attributes),
                "active" => (&s.active_attributes, &mut l.active_attributes),
                _ => continue,
            };
            if let Some(v) = src.get(*inner) {
                dst.insert((*inner).to_string(), v.clone());
            } else {
                dst.remove(*inner);
            }
        }
        sync_baked_styles(&mut l.children, &s.children);
    }
}

/// 快照键：常规属性原名；伪类属性编码为 `"桶:键"` 以与常规属性区分。
fn snap_key(prop: &str) -> String {
    PSEUDO_STYLE_PROPS
        .iter()
        .find(|(style_key, _, _, _)| *style_key == prop)
        .map(|(_, bucket, inner, _)| format!("{bucket}:{inner}"))
        .unwrap_or_else(|| prop.to_string())
}

/// 一条编译期样式规则。
#[derive(Debug, Clone, PartialEq)]
pub struct StyleRule {
    /// 所属皮肤组；`None` 表示恒启用，仅 `set_style_group(Some(g))` 命中时启用 `Some(g)`。
    pub group: Option<String>,
    /// 选择器原文（如 `"Button.primary"` / `"VLayout .card Button"`）。
    pub selector: String,
    /// 优先级三元组 `(#id 数, .class 数, tag 数)`。
    pub specificity: (u32, u32, u32),
    /// 文档顺序（全局递增，含 `Include` 展开序），同层后者胜。
    pub order: usize,
    /// 样式属性（保持声明顺序；同规则内重复键后者覆盖）。
    pub props: Vec<(String, AttrValue)>,
    /// 声明了 `!important` 的样式属性键（advice §2）：按 CSS 口径压过普通 inline 属性；
    /// 普通 inline 与 Style 规则之间仍保持 `inline > #id > .class > tag > theme`。
    pub important: Vec<String>,
}

/// 剥离属性尾部的 `!important` 标记；返回剥后的属性与标记是否存在。
pub fn strip_important(v: &AttrValue) -> (AttrValue, bool) {
    let s = match v {
        AttrValue::String(s) | AttrValue::Color(s) | AttrValue::Url(s) | AttrValue::Template(s) => s,
        _ => return (v.clone(), false),
    };
    let trimmed = s.trim_end();
    if let Some(head) = trimmed.strip_suffix("!important") {
        let head = head.trim_end().to_string();
        let out = match v {
            AttrValue::String(_) => AttrValue::String(head),
            AttrValue::Color(_) => AttrValue::Color(head),
            AttrValue::Url(_) => AttrValue::Url(head),
            _ => AttrValue::Template(head),
        };
        (out, true)
    } else {
        (v.clone(), false)
    }
}

impl StyleRule {
    /// 去重标识：`(group, selector, props)`。同一 `.ui` 多次解析/缓存失效时避免重复入表。
    pub fn dedupe_key(&self) -> String {
        let mut s = format!("{:?}|{}|", self.group, self.selector);
        for (k, v) in &self.props {
            s.push_str(k);
            s.push('=');
            s.push_str(&attr_value_repr(v));
            if self.important.iter().any(|ik| ik == k) {
                s.push_str("!important");
            }
            s.push(';');
        }
        s
    }

    /// 规则在给定分组下是否启用。
    pub fn enabled_for(&self, active_group: Option<&str>) -> bool {
        match (&self.group, active_group) {
            (None, _) => true,
            (Some(g), Some(a)) => g == a,
            (Some(_), None) => false,
        }
    }

    /// 选择器是否含 `[key=value]` 属性选择器。
    /// 运行期 `{{}}` 绑定改写属性时据此判断是否需要重算样式（advice #55）。
    pub fn has_attr_selector(&self) -> bool {
        parse_selector(&self.selector)
            .is_some_and(|parts| parts.iter().any(|p| !p.attrs.is_empty()))
    }

    /// 选择器是否含 `.class` 匹配（运行期 `class: {{field}}` 亦须重算）。
    pub fn has_class_selector(&self) -> bool {
        parse_selector(&self.selector)
            .is_some_and(|parts| parts.iter().any(|p| !p.classes.is_empty()))
    }

    /// 全部属性选择器涉及的属性键（去重），供运行期绑定增量过滤。
    pub fn attr_selector_keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        if let Some(parts) = parse_selector(&self.selector) {
            for p in parts {
                for (k, _) in p.attrs {
                    if !keys.contains(&k) {
                        keys.push(k);
                    }
                }
            }
        }
        keys
    }
}

/// `AttrValue` 的稳定字符串表示（用于去重键与运行期 `set_attr` 下发）。
pub fn attr_value_repr(v: &AttrValue) -> String {
    match v {
        AttrValue::Number(n, unit) => format!("{}{}", n, unit.as_deref().unwrap_or("")),
        AttrValue::String(s) | AttrValue::Color(s) | AttrValue::Url(s) | AttrValue::Template(s) => s.clone(),
        AttrValue::Interpolation(f) => format!("{{{{{f}}}}}"),
        AttrValue::Expression(e) => format!("{{{{{e}}}}}"),
        AttrValue::Bool(b) => b.to_string(),
        AttrValue::Weight(w) => w.to_string(),
        AttrValue::MatchParent => "match_parent".to_string(),
        AttrValue::WrapContent => "wrap_content".to_string(),
        AttrValue::Border(a, b, c) => format!("{} {} {}", attr_value_repr(a), attr_value_repr(b), attr_value_repr(c)),
        AttrValue::Values(vs) => vs.iter().map(attr_value_repr).collect::<Vec<_>>().join(" "),
    }
}

/// 简单选择器：`tag` / `.class` / `#id` / `[attr=value]` 可任意组合（如 `Button.primary#ok[data-status=ok]`）。
/// 属性选择器用于让 `Style` 直接按数据属性 / 状态类匹配（advice §9），
/// 视图模型只输出状态码等语义值，不再按皮肤拼颜色字符串。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleSelector {
    tag: Option<String>,
    classes: Vec<String>,
    id: Option<String>,
    attrs: Vec<(String, String)>,
}

impl SimpleSelector {
    fn parse(raw: &str) -> Option<Self> {
        let mut tag = None;
        let mut classes = Vec::new();
        let mut id = None;
        let mut attrs = Vec::new();
        let mut i = 0usize;
        let bytes = raw.as_bytes();
        while i < raw.len() {
            match bytes[i] {
                b'[' => {
                    let end = raw[i + 1..].find(']')? + i + 1;
                    let inner = raw[i + 1..end].trim();
                    let (k, v) = inner.split_once('=')?;
                    let k = k.trim();
                    let v = v.trim().trim_matches('"').trim_matches('\'');
                    if k.is_empty() || v.is_empty() {
                        return None;
                    }
                    attrs.push((k.to_string(), v.to_string()));
                    i = end + 1;
                }
                b'.' | b'#' => {
                    let kind = bytes[i];
                    i += 1;
                    let start = i;
                    while i < raw.len() && !matches!(bytes[i], b'.' | b'#' | b'[') {
                        i += 1;
                    }
                    let name = &raw[start..i];
                    if name.is_empty() {
                        return None;
                    }
                    if kind == b'.' {
                        classes.push(name.to_string());
                    } else if id.replace(name.to_string()).is_some() {
                        return None; // 同一简单选择器里两个 #id 无意义，判非法
                    }
                }
                _ => {
                    let start = i;
                    while i < raw.len() && !matches!(bytes[i], b'.' | b'#' | b'[') {
                        i += 1;
                    }
                    let name = &raw[start..i];
                    if tag.replace(name.to_string()).is_some() || name.starts_with(':') {
                        return None; // 不允许双 tag，也不支持伪类
                    }
                }
            }
        }
        if tag.is_none() && classes.is_empty() && id.is_none() && attrs.is_empty() {
            return None;
        }
        Some(Self { tag, classes, id, attrs })
    }

    fn specificity(&self) -> (u32, u32, u32) {
        (u32::from(self.id.is_some()), (self.classes.len() + self.attrs.len()) as u32, u32::from(self.tag.is_some()))
    }

    /// 按「运行期覆盖层优先、组件树次之」匹配选择器（advice #56）。
    /// 覆盖层只参与匹配，不改写 `Component.attributes` ⇒ `{{}}` 绑定源跨整树重建完整保留。
    fn matches_with(&self, comp: &Component, overrides: &RuntimeAttrOverrides) -> bool {
        if let Some(t) = &self.tag
            && &comp.tag != t {
                return false;
            }
        let have_id = override_attr(overrides, comp.id, "id")
            .map(|s| s.to_string())
            .or_else(|| match comp.attributes.get("id") {
                Some(AttrValue::String(s)) => Some(s.clone()),
                _ => None,
            });
        if let Some(want_id) = &self.id
            && have_id.as_deref() != Some(want_id.as_str()) {
                return false;
            }
        if !self.classes.is_empty() {
            let have: Vec<String> = match override_attr(overrides, comp.id, "class") {
                Some(s) => s.split_whitespace().map(|x| x.to_string()).collect(),
                None => comp_class_list(comp).into_iter().map(|s| s.to_string()).collect(),
            };
            if !self.classes.iter().all(|c| have.iter().any(|h| h == c)) {
                return false;
            }
        }
        if !self.attrs.is_empty()
            && !self.attrs.iter().all(|(k, want)| {
                let have = override_attr(overrides, comp.id, k)
                    .map(|s| s.to_string())
                    .or_else(|| comp.attributes.get(k).map(attr_value_repr));
                have.as_deref() == Some(want.as_str())
            })
        {
            return false;
        }
        true
    }
}

/// 运行期 `{{}}` 绑定求值出的选择器属性覆盖层：`widget_id → 属性名 → 字面值`（advice #56）。
///
/// 与直接写 `Component.attributes` 的区别：后者会把 `data-status: {{data_status}}` 冲成静态
/// 字符串，使 `apply_layout_bindings` 整树重建时重新登记的 `attr_bindings` 永久丢掉该绑定；
/// 覆盖层则让选择器匹配、换肤重放都看到运行期字面值，同时组件树始终是原始 DSL 重放源。
pub type RuntimeAttrOverrides = HashMap<u64, HashMap<String, String>>;

fn override_attr<'a>(overrides: &'a RuntimeAttrOverrides, id: u64, key: &str) -> Option<&'a str> {
    overrides.get(&id).and_then(|m| m.get(key)).map(|s| s.as_str())
}

/// 解析选择器：空白分隔的后代链（右端为目标自身，左端为祖先）。返回 `None` 表示非法选择器。
pub fn parse_selector(selector: &str) -> Option<Vec<SimpleSelector>> {
    // 明确拒绝伪类、子代/相邻/兄弟组合器与逗号分组；`[...]` 属性选择器由 SimpleSelector::parse 单独校验。
    if selector.contains([':', '>', '+', '~', ',']) {
        return None;
    }
    let parts: Vec<SimpleSelector> = selector
        .split_whitespace()
        .map(SimpleSelector::parse)
        .collect::<Option<Vec<_>>>()?;
    if parts.is_empty() {
        return None;
    }
    Some(parts)
}

/// 选择器三元组权重。
pub fn selector_specificity(selector: &str) -> Option<(u32, u32, u32)> {
    let parts = parse_selector(selector)?;
    Some(parts.iter().fold((0, 0, 0), |acc, p| {
        let s = p.specificity();
        (acc.0 + s.0, acc.1 + s.1, acc.2 + s.2)
    }))
}

/// 从组件 `class` 属性取类名列表（空格分隔，全等匹配，非前缀）。
pub fn comp_class_list(comp: &Component) -> Vec<&str> {
    match comp.attributes.get("class") {
        Some(AttrValue::String(s)) => s.split_whitespace().collect(),
        _ => Vec::new(),
    }
}

/// 从 `Style` 组件构造规则；缺少 `selector` 或选择器非法返回 `None`。
pub fn rule_from_component(comp: &Component, order: usize) -> Option<StyleRule> {
    let selector = match comp.attributes.get("selector") {
        Some(AttrValue::String(s)) => s.clone(),
        _ => return None,
    };
    let specificity = selector_specificity(&selector)?;
    let group = match comp.attributes.get("group") {
        Some(AttrValue::String(s)) if !s.trim().is_empty() => Some(s.clone()),
        _ => None,
    };
    let mut props = Vec::new();
    let mut important = Vec::new();
    for key in ALL_STYLE_PROPS {
        if let Some(v) = comp.attributes.get(*key) {
            let (v, imp) = strip_important(v);
            if imp {
                important.push((*key).to_string());
            }
            props.push(((*key).to_string(), v));
        }
    }
    if props.is_empty() {
        return None;
    }
    Some(StyleRule { group, selector, specificity, order, props, important })
}

/// 递归摘除树中所有 `Style` 块（顶层 / 容器内均可），按文档顺序返回规则。
///
/// 顺序是 T2「同层后者胜」的唯一依据：`order` 由先序遍历的摘除次序决定；
/// `Include` 内联发生在解析之前，故展开序自然落进本序。
pub fn extract_style_blocks(components: &mut Vec<Component>, start_order: usize) -> Vec<StyleRule> {
    let mut rules = Vec::new();
    let mut order = start_order;
    let mut i = 0;
    while i < components.len() {
        if components[i].tag == "Style" {
            let comp = components.remove(i);
            if let Some(rule) = rule_from_component(&comp, order) {
                rules.push(rule);
                order += 1;
            }
            continue;
        }
        let child_rules = extract_style_blocks(&mut components[i].children, order);
        order += child_rules.len();
        rules.extend(child_rules);
        i += 1;
    }
    rules
}

/// 祖先的轻量快照（只保留选择器需要的 tag / id / class），避免递归时同时持有组件树的不可变与可变借用。
#[derive(Debug, Clone)]
struct Ancestor {
    tag: String,
    id: Option<String>,
    classes: Vec<String>,
    attrs: Vec<(String, String)>,
}

impl Ancestor {
    fn of_with(comp: &Component, overrides: &RuntimeAttrOverrides) -> Self {
        let o = overrides.get(&comp.id);
        let mut attrs: Vec<(String, String)> = comp.attributes.iter()
            .filter(|(k, _)| !k.starts_with('@') && !ALL_STYLE_PROPS.contains(&k.as_str()) && *k != "class" && *k != "id")
            .filter(|(k, _)| o.is_none_or(|m| !m.contains_key(*k)))
            .map(|(k, v)| (k.clone(), attr_value_repr(v)))
            .collect();
        if let Some(o) = o {
            for (k, v) in o {
                if !k.starts_with('@') && !ALL_STYLE_PROPS.contains(&k.as_str()) && k != "class" && k != "id" {
                    attrs.push((k.clone(), v.clone()));
                }
            }
        }
        Self {
            tag: comp.tag.clone(),
            id: o.and_then(|m| m.get("id"))
                .cloned()
                .or_else(|| match comp.attributes.get("id") {
                    Some(AttrValue::String(s)) => Some(s.clone()),
                    _ => None,
                }),
            classes: match o.and_then(|m| m.get("class")) {
                Some(s) => s.split_whitespace().map(|x| x.to_string()).collect(),
                None => comp_class_list(comp).into_iter().map(|s| s.to_string()).collect(),
            },
            attrs,
        }
    }

    fn matches(&self, sel: &SimpleSelector) -> bool {
        if sel.tag.as_deref().is_some_and(|t| t != self.tag) {
            return false;
        }
        if let Some(want_id) = &sel.id
            && self.id.as_deref() != Some(want_id.as_str()) {
                return false;
            }
        if !self.classes.iter().all(|c| sel.classes.iter().any(|want| want == c)) {
            return false;
        }
        sel.attrs.iter().all(|(k, want)| self.attrs.iter().any(|(ak, av)| ak == k && av == want))
    }
}

/// 以 `target` + `ancestors`（自近及远）匹配已解析的后代选择器（运行期覆盖层优先）。
fn matches_chain_with(
    parts: &[SimpleSelector],
    target: &Component,
    ancestors: &[Ancestor],
    overrides: &RuntimeAttrOverrides,
) -> bool {
    let Some((last, rest)) = parts.split_last() else { return false };
    if !last.matches_with(target, overrides) {
        return false;
    }
    let mut ancestor_idx = 0usize;
    for want in rest.iter().rev() {
        let mut found = false;
        while ancestor_idx < ancestors.len() {
            let c = &ancestors[ancestor_idx];
            ancestor_idx += 1;
            if c.matches(want) {
                found = true;
                break;
            }
        }
        if !found {
            return false;
        }
    }
    true
}

/// 记录每个组件的**原始 inline 样式属性**（在首次应用 Style 之前抓一次，component.id 全局唯一）。
/// 运行期切换皮肤分组时先按此表还原 inline，再重放新规则，保证幂等、不把旧皮肤残留当 inline。
/// 伪类属性以 `"桶:键"` 编码（见 `snap_key`）。
pub type InlineStyleSnapshot = HashMap<u64, HashMap<String, AttrValue>>;

/// 取组件某桶的 inline 样式属性（桶为空表示常规 `attributes`）。
fn pseudo_map<'a>(comp: &'a Component, bucket: &str) -> &'a HashMap<String, AttrValue> {
    match bucket {
        "hover" => &comp.hover_attributes,
        "clicked" => &comp.clicked_attributes,
        "pressed" => &comp.pressed_attributes,
        "active" => &comp.active_attributes,
        _ => &comp.attributes,
    }
}

fn pseudo_map_mut<'a>(comp: &'a mut Component, bucket: &str) -> &'a mut HashMap<String, AttrValue> {
    match bucket {
        "hover" => &mut comp.hover_attributes,
        "clicked" => &mut comp.clicked_attributes,
        "pressed" => &mut comp.pressed_attributes,
        "active" => &mut comp.active_attributes,
        _ => &mut comp.attributes,
    }
}

/// 抓单个组件当前的 inline 样式属性（快照键 → 值）。
fn inline_styles_of(comp: &Component) -> HashMap<String, AttrValue> {
    let mut out = HashMap::new();
    for k in STYLE_PROPS {
        if let Some(v) = comp.attributes.get(*k) {
            out.insert((*k).to_string(), v.clone());
        }
    }
    for (style_key, bucket, inner, _) in PSEUDO_STYLE_PROPS {
        if let Some(v) = pseudo_map(comp, bucket).get(*inner) {
            out.insert(snap_key(style_key), v.clone());
        }
    }
    out
}

/// 把 inline 样式属性抓进快照（仅首次；已存在则不动）。
pub fn capture_inline_styles(components: &[Component], snap: &mut InlineStyleSnapshot) {
    for c in components {
        snap.entry(c.id).or_insert_with(|| inline_styles_of(c));
        capture_inline_styles(&c.children, snap);
    }
}

/// 为 Repeater 合成节点登记 inline 基线（advice #54 + #57）。
///
/// `template` 是解析期模板母版（其 id 在 `baseline` 中保有真正的 inline 快照），
/// `skeleton` 是换发新 id、但尚未烘行数据的骨架（保留 `{{}}` 绑定形态），
/// `synthetic` 是按当前行烘值后的注入节点。
///
/// 合成节点的 inline 基线 = **母版原始 inline** + **骨架中 `{{}}` 样式绑定烘出的字面值**。
/// 解析期 Style 规则烘进模板母版的默认样式绝不登记为 inline —— 否则它会被当成
/// 「inline 恒胜」基线永久压住后续 `[key=value]` 属性选择器（advice #57 根因）。
pub fn capture_synthetic_inline_styles(
    template: Option<&Component>,
    skeleton: &Component,
    synthetic: &Component,
    baseline: &InlineStyleSnapshot,
    out: &mut InlineStyleSnapshot,
) {
    let mut inline = template
        .and_then(|t| baseline.get(&t.id))
        .cloned()
        .unwrap_or_default();
    let is_bound = |v: Option<&AttrValue>| match v {
        Some(AttrValue::Interpolation(_)) | Some(AttrValue::Expression(_)) | Some(AttrValue::Template(_)) => true,
        // 双引号 `{{field}}` 插值在词法层是 `AttrValue::String`（advice #56 口径）。
        Some(AttrValue::String(s)) => s.contains("{{"),
        _ => false,
    };
    for k in STYLE_PROPS {
        if is_bound(skeleton.attributes.get(*k))
            && let Some(v) = synthetic.attributes.get(*k) {
                inline.insert((*k).to_string(), v.clone());
            }
    }
    for (style_key, bucket, inner, _) in PSEUDO_STYLE_PROPS {
        if is_bound(pseudo_map(skeleton, bucket).get(*inner))
            && let Some(v) = pseudo_map(synthetic, bucket).get(*inner) {
                inline.insert(snap_key(style_key), v.clone());
            }
    }
    out.entry(synthetic.id).or_insert(inline);
    let t_children = template.map(|t| t.children.as_slice()).unwrap_or(&[]);
    for ((tc, sc), cc) in t_children.iter().zip(&skeleton.children).zip(&synthetic.children) {
        capture_synthetic_inline_styles(Some(tc), sc, cc, baseline, out);
    }
}

/// 从组件树取「快照键 → 当前样式值」，供运行期 diff 下发到 widget。
pub fn current_style_values(comp: &Component) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for k in STYLE_PROPS {
        if let Some(v) = comp.attributes.get(*k) {
            out.insert((*k).to_string(), attr_value_repr(v));
        }
    }
    for (style_key, bucket, inner, _) in PSEUDO_STYLE_PROPS {
        if let Some(v) = pseudo_map(comp, bucket).get(*inner) {
            // 用规范样式键（`active-background-color`），不是快照键（`active:background-color`）：
            // 重放 diff 会把它交给 `widget_attr_for_style_prop` 映射到运行期属性
            //（`active-bg-color` / `hover-text-color` …），带冒号的快照键会全部落空。
            out.insert((*style_key).to_string(), attr_value_repr(v));
        }
    }
    out
}

/// 在组件树上应用启用规则；`inline` 属性永远胜出，同层后者胜。
///
/// `snap` 非空时先按快照还原 inline 样式属性（含删掉此前 Style 注入的键），使重复应用幂等；
/// `snap` 为空时直接以当前树上的属性为 inline（适用于独立单测）。
pub fn apply_styles(components: &mut [Component], rules: &[StyleRule], active_group: Option<&str>, snap: &InlineStyleSnapshot) {
    apply_styles_with_tokens(components, rules, active_group, snap, &StyleTokens::new());
}

/// 带运行期 token 表的样式应用；`Style` 规则里的 `var(--name)` 按 `tokens` 展开。
pub fn apply_styles_with_tokens(
    components: &mut [Component],
    rules: &[StyleRule],
    active_group: Option<&str>,
    snap: &InlineStyleSnapshot,
    tokens: &StyleTokens,
) {
    apply_styles_with_tokens_and_overrides(components, rules, active_group, snap, tokens, &RuntimeAttrOverrides::new());
}

/// 同上，但选择器匹配时优先读取运行期属性覆盖层（advice #56）。
pub fn apply_styles_with_tokens_and_overrides(
    components: &mut [Component],
    rules: &[StyleRule],
    active_group: Option<&str>,
    snap: &InlineStyleSnapshot,
    tokens: &StyleTokens,
    overrides: &RuntimeAttrOverrides,
) {
    if snap.is_empty() {
        // 单测 / 未建快照的调用：把当前树上的属性视作 inline 基线。
        let mut owned = InlineStyleSnapshot::new();
        capture_inline_styles(components, &mut owned);
        apply_styles_rec(components, rules, active_group, &owned, &[], tokens, overrides);
    } else {
        apply_styles_rec(components, rules, active_group, snap, &[], tokens, overrides);
    }
}

fn apply_styles_rec(
    components: &mut [Component],
    rules: &[StyleRule],
    active_group: Option<&str>,
    snap: &InlineStyleSnapshot,
    ancestors: &[Ancestor],
    tokens: &StyleTokens,
    overrides: &RuntimeAttrOverrides,
) {
    // 收集本层所有启用规则，按 (specificity, order) 稳定排序 —— 同层后者胜。
    let mut enabled: Vec<&StyleRule> = rules.iter().filter(|r| r.enabled_for(active_group)).collect();
    enabled.sort_by_key(|r| (r.specificity, r.order));
    for comp in components.iter_mut() {
        let mut winners: Vec<(String, AttrValue)> = Vec::new();
        let mut important_winners: Vec<(String, AttrValue)> = Vec::new();
        for rule in &enabled {
            let Some(parts) = parse_selector(&rule.selector) else { continue };
            if !matches_chain_with(&parts, comp, ancestors, overrides) {
                continue;
            }
            for (k, v) in &rule.props {
                let resolved = resolve_style_value(v, tokens);
                let bucket = if rule.important.iter().any(|ik| ik == k) {
                    &mut important_winners
                } else {
                    &mut winners
                };
                if let Some(slot) = bucket.iter_mut().find(|(wk, _)| wk == k) {
                    slot.1 = resolved;
                } else {
                    bucket.push((k.clone(), resolved));
                }
            }
        }

        // 先按快照还原 inline 样式属性，剔除旧 Style 注入；再逐项应用赢家（inline 恒胜，
        // 但声明 `!important` 的 Style 规则压过普通 inline，advice §2）。
        // advice #54：Repeater 合成节点的 inline 基线由工厂在注入时登记进快照
        // （见 `widget_factory.rs::expand_repeaters_in`），此处仍严格按快照判定 inline。
        let inline = snap.get(&comp.id);
        let mut keys: Vec<String> = ALL_STYLE_PROPS.iter().map(|k| snap_key(k)).collect();
        keys.extend(winners.iter().map(|(k, _)| snap_key(k)));
        keys.extend(important_winners.iter().map(|(k, _)| snap_key(k)));
        keys.sort_unstable();
        keys.dedup();
        // 运行期 `{{}}` 绑定（插值 / 表达式 / 模板）由视图模型驱动，class Style 规则**永不可覆盖**。
        // Repeater 展开出的合成节点不在 INLINE_STYLES 快照里（快照抓的是解析期母版），
        // 换肤重放时若仅按快照还原，这些节点的 hover/active 绑定会被规则冲成静态色，
        // 表现为「切主题后悬浮卡片边框/按钮背景不变色」。先扣下当前绑定形态，循环后无条件回灌。
        let mut live_bindings: Vec<(String, String, AttrValue)> = Vec::new();
        for key in &keys {
            let (bucket, inner) = PSEUDO_STYLE_PROPS
                .iter()
                .find(|(style_key, _, _, _)| snap_key(style_key) == *key)
                .map(|(_, bucket, inner, _)| (*bucket, *inner))
                .unwrap_or(("", key.as_str()));
            if let Some(v) = pseudo_map(comp, bucket).get(inner)
                && matches!(v, AttrValue::Interpolation(_) | AttrValue::Expression(_) | AttrValue::Template(_)) {
                    live_bindings.push((bucket.to_string(), inner.to_string(), v.clone()));
                }
        }
        for key in keys {
            let (bucket, inner) = PSEUDO_STYLE_PROPS
                .iter()
                .find(|(style_key, _, _, _)| snap_key(style_key) == key)
                .map(|(_, bucket, inner, _)| (*bucket, *inner))
                .unwrap_or(("", key.as_str()));
            if let Some((_, v)) = important_winners.iter().find(|(wk, _)| snap_key(wk) == key) {
                pseudo_map_mut(comp, bucket).insert(inner.to_string(), v.clone());
                continue;
            }
            if let Some(inline_map) = inline {
                if let Some(v) = inline_map.get(&key) {
                    // inline 恒胜，但其值允许是 var(--token)：按当前 token 表展开，
                    // 使不依赖 class 的组件（如 :clicked 浅底、危险星号）也能随皮肤重放。
                    let resolved = resolve_style_value(v, tokens);
                    pseudo_map_mut(comp, bucket).insert(inner.to_string(), resolved);
                    continue;
                }
                pseudo_map_mut(comp, bucket).remove(inner);
            }
            if let Some((_, v)) = winners.iter().find(|(wk, _)| snap_key(wk) == key) {
                pseudo_map_mut(comp, bucket).insert(inner.to_string(), v.clone());
            }
        }
        for (bucket, inner, v) in live_bindings {
            pseudo_map_mut(comp, &bucket).insert(inner, v);
        }
        let mut next_ancestors = Vec::with_capacity(ancestors.len() + 1);
        next_ancestors.push(Ancestor::of_with(comp, overrides));
        next_ancestors.extend(ancestors.iter().cloned());
        apply_styles_rec(&mut comp.children, rules, active_group, snap, &next_ancestors, tokens, overrides);
    }
}

/// 在组件树里按自顶向下的下标路径定位节点。
pub fn component_path(components: &[Component], id: u64) -> Option<Vec<usize>> {
    fn walk(components: &[Component], id: u64, prefix: &mut Vec<usize>) -> bool {
        for (i, c) in components.iter().enumerate() {
            if c.id == id {
                prefix.push(i);
                return true;
            }
            prefix.push(i);
            if walk(&c.children, id, prefix) {
                return true;
            }
            prefix.pop();
        }
        false
    }
    let mut path = Vec::new();
    walk(components, id, &mut path).then_some(path)
}

/// 按路径只读访问组件节点。
pub fn component_at_path<'a>(components: &'a [Component], path: &[usize]) -> Option<&'a Component> {
    let mut cursor = components;
    let (last, prefix) = path.split_last()?;
    for &idx in prefix {
        cursor = &cursor.get(idx)?.children;
    }
    cursor.get(*last)
}

/// 按路径可变访问组件节点。
pub fn component_at_path_mut<'a>(components: &'a mut [Component], path: &[usize]) -> Option<&'a mut Component> {
    let (last, prefix) = path.split_last()?;
    let mut cursor = components;
    for &idx in prefix {
        cursor = &mut cursor.get_mut(idx)?.children;
    }
    cursor.get_mut(*last)
}

/// 对 `path` 指向的节点及其子树重放样式规则，并保留从根到父的真实祖先链。
///
/// 与 [`apply_styles_with_tokens`] 的差别是**局部性**：运行期 `{{}}` 绑定改写某个节点的
/// `data-*` 后，只重算该节点子树，不整树 sweep；而祖先链一致保证了
/// `[data-theme=dark] .card` 这类后代属性选择器仍能命中（advice #55）。
/// inline 基线仍由 `snap` 守护，运行期绑定形态仍受保护（advice #54）。
pub fn apply_styles_at_path_with_tokens(
    components: &mut [Component],
    path: &[usize],
    rules: &[StyleRule],
    active_group: Option<&str>,
    snap: &InlineStyleSnapshot,
    tokens: &StyleTokens,
) -> bool {
    apply_styles_at_path_with_tokens_and_overrides(
        components, path, rules, active_group, snap, tokens, &RuntimeAttrOverrides::new(),
    )
}

/// 同上，并附带运行期属性覆盖层（advice #56）。
pub fn apply_styles_at_path_with_tokens_and_overrides(
    components: &mut [Component],
    path: &[usize],
    rules: &[StyleRule],
    active_group: Option<&str>,
    snap: &InlineStyleSnapshot,
    tokens: &StyleTokens,
    overrides: &RuntimeAttrOverrides,
) -> bool {
    let Some((_, prefix)) = path.split_last() else { return false };
    // `apply_styles_rec` 的 ancestors 是自近及远，故把自根向下的前缀反转。
    let mut ancestors = Vec::with_capacity(prefix.len());
    let mut cursor: &mut [Component] = components;
    for &idx in prefix {
        let Some(c) = cursor.get_mut(idx) else { return false };
        ancestors.insert(0, Ancestor::of_with(c, overrides));
        cursor = &mut c.children;
    }
    let Some(target) = component_at_path_mut(components, path) else { return false };
    apply_styles_rec(std::slice::from_mut(target), rules, active_group, snap, &ancestors, tokens, overrides);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tokenizer::parse_layout;

    /// 门禁：`ALL_STYLE_PROPS` 必须与 `STYLE_PROPS` + `PSEUDO_STYLE_PROPS` 同源，防止两处手抄漂移。
    #[test]
    fn all_style_props_match_sources() {
        let expected: Vec<&str> = STYLE_PROPS
            .iter()
            .copied()
            .chain(PSEUDO_STYLE_PROPS.iter().map(|(style_key, _, _, _)| *style_key))
            .collect();
        assert_eq!(
            ALL_STYLE_PROPS, expected.as_slice(),
            "ALL_STYLE_PROPS 与 STYLE_PROPS + PSEUDO_STYLE_PROPS 不一致，请同步更新"
        );
        // Code 语法配色（含注释色）必须允许由 Style class 下发并随换肤 token 重放。
        for key in ["keyword-color", "string-color", "comment-color", "number-color", "type-color", "func-color"] {
            assert!(STYLE_PROPS.contains(&key), "Style 白名单缺少 {key}");
        }
    }

    /// 无 Style 块时 inline `var(--token)` 也必须展开（path_animation.ui 移动块按钮契约）。
    #[test]
    fn expand_inline_style_tokens_resolves_with_no_style_rules() {
        let mut comps = parse_layout(
            r#"VLayout { background-color: "var(--surface-alt)"
                Button { background-color: "var(--primary)" color: "var(--surface)"
                    :hover { background-color: "var(--primary-pressed)" } } }"#,
        );
        let tokens = StyleTokens::from([
            ("surface-alt".into(), "#f8fafd".into()),
            ("primary".into(), "#7a4fe8".into()),
            ("surface".into(), "#ffffff".into()),
            ("primary-pressed".into(), "#6336d1".into()),
        ]);
        expand_inline_style_tokens(&mut comps, &tokens);
        assert_eq!(
            comps[0].attributes.get("background-color").map(attr_value_repr).as_deref(),
            Some("#f8fafd")
        );
        let b = &comps[0].children[0];
        assert_eq!(
            b.attributes.get("background-color").map(attr_value_repr).as_deref(),
            Some("#7a4fe8")
        );
        assert_eq!(
            b.attributes.get("color").map(attr_value_repr).as_deref(),
            Some("#ffffff")
        );
        assert_eq!(
            b.hover_attributes.get("background-color").map(attr_value_repr).as_deref(),
            Some("#6336d1")
        );
        assert_eq!(b.attributes.get("text"), None, "只展开样式属性，不增删其它键");
        // 渐变串中嵌 token 也要展开（button.ui 渐变边框）。
        assert_eq!(
            expand_token_refs("linear-gradient(to right, #F56C6C, var(--primary))", &tokens),
            "linear-gradient(to right, #F56C6C, #7a4fe8)"
        );
    }

    fn parse_rules(dsl: &str) -> (Vec<Component>, Vec<StyleRule>) {
        let mut comps = parse_layout(dsl);
        let rules = extract_style_blocks(&mut comps, 0);
        (comps, rules)
    }

    fn find<'a>(comps: &'a [Component], tag: &str) -> Option<&'a Component> {
        comps.iter().find(|c| c.tag == tag).or_else(|| comps.iter().find_map(|c| find(&c.children, tag)))
    }

    fn get<'a>(c: &'a Component, key: &str) -> Option<&'a str> {
        match c.attributes.get(key) {
            Some(AttrValue::String(s)) | Some(AttrValue::Color(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    /// 换肤重放不得冲掉运行期 `{{}}` 绑定，尤其是不在 inline 快照里的 Repeater 合成节点：
    /// 卡片 hover 的 `border-color` / 按钮 `background-color` 一旦被 class 规则覆盖成静态色，
    /// 切主题后悬浮就再也不会整体变色。
    #[test]
    fn style_replay_preserves_binding_attrs_without_inline_snapshot() {
        let (mut t, r) = parse_rules(r##"
            Style { selector: ".skin-card" background-color: "#ffffff" border-color: "#eeeeee" }
            Style { selector: ".skin-btn" background-color: "#eef5ff" color: "#2f6fed" }
            FrameLayout {
                class: "skin-card"
                background-color: {{hovered_index == 0 ? "#f6f9fe" : "#fbfcfe"}}
                border-color: {{hovered_index == 0 ? "#cfe0ff" : "#e4e7ed"}}
                Button {
                    class: "skin-btn"
                    background-color: {{hovered_index == 0 ? "#2f6fed" : "#eef5ff"}}
                    color: {{hovered_index == 0 ? "#ffffff" : "#2f6fed"}}
                }
            }
        "##);
        // 空快照模拟 Repeater 展开的合成节点（无解析期 inline 存档）
        apply_styles_with_tokens(&mut t, &r, None, &InlineStyleSnapshot::new(), &StyleTokens::new());
        let card = &t[0];
        let btn = &card.children[0];
        assert!(matches!(card.attributes.get("background-color"), Some(AttrValue::Expression(_))));
        assert!(matches!(card.attributes.get("border-color"), Some(AttrValue::Expression(s)) if s.contains("hovered_index")));
        assert!(matches!(btn.attributes.get("background-color"), Some(AttrValue::Expression(s)) if s.contains("#2f6fed")));
        assert!(matches!(btn.attributes.get("color"), Some(AttrValue::Expression(_))));
    }

    /// 金标 20+ 例：逐条对应 `documents/zh/style.md` 的「金标 20 例」表。
    #[test]
    fn golden_cases() {
        // 1 / 2：tag 命中与不误伤
        let (mut t, r) = parse_rules(r##"
            Style { selector: "Button" background-color: "#111111" }
            VLayout { Button {} Label {} }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        assert_eq!(get(find(&t, "Button").unwrap(), "background-color"), Some("#111111"), "例1");
        assert_eq!(get(find(&t, "Label").unwrap(), "background-color"), None, "例2");

        // 3 / 4 / 5：class 命中、多值、前缀不误中
        let (mut t, r) = parse_rules(r##"
            Style { selector: ".primary" background-color: "#222222" color: "#333333" }
            VLayout { Button { class: "primary" } Button { class: "large primary" } }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        let btns: Vec<&Component> = t[0].children.iter().collect();
        assert_eq!(get(btns[0], "background-color"), Some("#222222"), "例3");
        assert_eq!(get(btns[1], "color"), Some("#333333"), "例4");
        let (mut t, r) = parse_rules(r##"
            Style { selector: ".pri" color: "#333333" }
            VLayout { Button { class: "primary" } }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        assert_eq!(get(&t[0].children[0], "color"), None, "例5：类名全等，非前缀");

        // 6 / 7 / 8 / 9：#id 与复合选择器
        let (mut t, r) = parse_rules(r##"
            Style { selector: "#ok" background-color: "#444444" }
            Style { selector: "Button.primary" color: "#555555" }
            Style { selector: "Button#ok.primary" border-color: "#666666" }
            VLayout {
                Button { id: "ok" class: "primary" }
                Label { class: "primary" }
            }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        let b = &t[0].children[0];
        assert_eq!(get(b, "background-color"), Some("#444444"), "例6");
        assert_eq!(get(b, "color"), Some("#555555"), "例7");
        assert_eq!(get(b, "border-color"), Some("#666666"), "例9");
        assert_eq!(get(&t[0].children[1], "color"), None, "例8：tag 必须同时匹配");

        // 10 / 11 / 12：后代链
        let (mut t, r) = parse_rules(r##"
            Style { selector: "VLayout .card Button" color: "#777777" }
            Style { selector: ".card VLayout Button" color: "#111111" }
            Style { selector: "VLayout Button" font-weight: "bold" }
            VLayout { HLayout { class: "card" BoxLayout { Button {} } } }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        let b = find(&t, "Button").unwrap();
        assert_eq!(get(b, "color"), Some("#777777"), "例10 / 例11：祖先有序且不必相邻");
        assert_eq!(get(b, "font-weight"), Some("bold"), "例12：后代不要求相邻");

        // 13 / 14 / 15 / 16：优先级三元组
        let (mut t, r) = parse_rules(r##"
            Style { selector: "Button" background-color: "#111111" }
            Style { selector: ".primary" background-color: "#222222" }
            Style { selector: "#ok" background-color: "#444444" }
            VLayout { HLayout { class: "card" Button { id: "ok" class: "primary" } } }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        let b = find(&t, "Button").unwrap();
        assert_eq!(get(b, "background-color"), Some("#444444"), "例13：#id > .class > tag");
        let (mut t, r) = parse_rules(r##"
            Style { selector: "Button" color: "#111111" }
            Style { selector: ".primary" color: "#222222" }
            Style { selector: "Button.primary" color: "#555555" }
            Style { selector: "VLayout .card Button" color: "#777777" }
            VLayout { HLayout { class: "card" Button { class: "primary" } } }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        assert_eq!(get(find(&t, "Button").unwrap(), "color"), Some("#777777"), "例14/15/16：(0,1,2) 胜出");

        // 17：inline 压过 #id
        let (mut t, r) = parse_rules(r##"
            Style { selector: "#ok" background-color: "#444444" }
            VLayout { Button { id: "ok" background-color: "#999999" } }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        assert_eq!(get(find(&t, "Button").unwrap(), "background-color"), Some("#999999"), "例17");

        // 18：同层后者胜
        let (mut t, r) = parse_rules(r##"
            Style { selector: "Button" background-color: "#111111" }
            Style { selector: "Button" background-color: "#AAAAAA" }
            VLayout { Button {} }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        assert_eq!(get(find(&t, "Button").unwrap(), "background-color"), Some("#AAAAAA"), "例18");

        // 19：按属性逐项层叠，不整条互斥
        let (mut t, r) = parse_rules(r##"
            Style { selector: ".primary" color: "#BBBBBB" background-color: "#CCCCCC" }
            Style { selector: "#ok" color: "#DDDDDD" }
            VLayout { Button { id: "ok" class: "primary" } }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        let b = find(&t, "Button").unwrap();
        assert_eq!(get(b, "color"), Some("#DDDDDD"), "例19 color");
        assert_eq!(get(b, "background-color"), Some("#CCCCCC"), "例19 background-color");

        // 20：theme 回退（未指定属性保持 None）
        let (mut t, r) = parse_rules(r##"
            Style { selector: ".primary" font-weight: "bold" }
            VLayout { Button { class: "primary" } }
        "##);
        apply_styles(&mut t, &r, None, &InlineStyleSnapshot::new());
        let b = find(&t, "Button").unwrap();
        assert_eq!(get(b, "font-weight"), Some("bold"), "例20");
        assert_eq!(get(b, "background-color"), None, "例20：未指定属性回落 theme");

        // 21 / 22 / 23：group 皮肤分组
        let (mut t, r) = parse_rules(r##"
            Style { selector: "Button" background-color: "#111111" }
            Style { group: "green" selector: "Button" background-color: "#00AA55" color: "#00AA55" }
            Style { group: "green" selector: "#ok" color: "#00AA55" }
            VLayout { Button {} Button { id: "ok" color: "#999999" } }
        "##);
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);
        apply_styles(&mut t, &r, None, &snap);
        let btns: Vec<&Component> = t[0].children.iter().collect();
        assert_eq!(get(btns[0], "background-color"), Some("#111111"), "例21：组未启用");
        apply_styles(&mut t, &r, Some("green"), &snap);
        let btns: Vec<&Component> = t[0].children.iter().collect();
        assert_eq!(get(btns[0], "background-color"), Some("#00AA55"), "例22：组启用后同层后者胜");
        assert_eq!(get(btns[1], "color"), Some("#999999"), "例23：group 不越过 inline");
        apply_styles(&mut t, &r, None, &snap);
        assert_eq!(get(&t[0].children[0], "background-color"), Some("#111111"), "切回默认组不留残留");
    }

    /// 伪类属性扩展（选择器仍只四类）：`:hover` / `:active` 强调色随皮肤分组切换，inline 伪类优先。
    #[test]
    fn pseudo_style_props_follow_group_without_rebuilding() {
        let (mut t, r) = parse_rules(r##"
            Style { selector: ".toggle" hover-color: "#409EFF" active-background-color: "#ecf5ff" }
            Style { group: "green" selector: ".toggle" hover-color: "#18A058" active-background-color: "#e8f7ef" }
            VLayout { Button { class: "toggle" } Button { class: "toggle" :hover { color: "#999999" } } }
        "##);
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);
        apply_styles(&mut t, &r, None, &snap);
        let b0 = &t[0].children[0];
        assert_eq!(b0.hover_attributes.get("color").map(attr_value_repr).as_deref(), Some("#409EFF"));
        assert_eq!(b0.active_attributes.get("background-color").map(attr_value_repr).as_deref(), Some("#ecf5ff"));
        assert_eq!(widget_attr_for_style_prop("hover-color"), "hover-text-color");
        assert_eq!(widget_attr_for_style_prop("active-background-color"), "active-bg-color");
        let b1 = &t[0].children[1];
        assert_eq!(b1.hover_attributes.get("color").map(attr_value_repr).as_deref(), Some("#999999"), "inline 伪类优先");

        apply_styles(&mut t, &r, Some("green"), &snap);
        let b0 = &t[0].children[0];
        assert_eq!(b0.hover_attributes.get("color").map(attr_value_repr).as_deref(), Some("#18A058"));
        assert_eq!(b0.active_attributes.get("background-color").map(attr_value_repr).as_deref(), Some("#e8f7ef"));
        apply_styles(&mut t, &r, None, &snap);
        assert_eq!(t[0].children[0].hover_attributes.get("color").map(attr_value_repr).as_deref(), Some("#409EFF"), "切回不留残留");
    }

    #[test]
    fn style_blocks_are_removed_from_widget_tree_at_any_depth() {
        let mut t = parse_layout(r##"
            Style { selector: "Button" color: "#123456" }
            VLayout {
                Style { selector: ".card" background-color: "#ffffff" }
                Button { class: "card" }
            }
        "##);
        let rules = extract_style_blocks(&mut t, 0);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].order, 0);
        assert_eq!(rules[1].order, 1);
        assert_eq!(t.len(), 1, "顶层 Style 应摘除");
        assert_eq!(t[0].children.len(), 1, "容器内 Style 应摘除");
        assert_eq!(t[0].children[0].tag, "Button");
    }

    #[test]
    fn rejects_invalid_selectors_and_non_style_props() {
        assert!(parse_selector("Button:hover").is_none(), "不做伪类");
        assert!(parse_selector("VLayout > Button").is_none(), "不做子代/组合器");
        assert!(parse_selector("#a#b").is_none(), "同 simple 选择器不允许多 #id");
        let comp = parse_layout(r##"Style { selector: "Button" text: "x" width: 10px }"##).remove(0);
        assert!(rule_from_component(&comp, 0).is_none(), "非样式属性不得构成规则");
        let comp = parse_layout(r##"Style { selector: "Button" color: "#ff0000" }"##).remove(0);
        assert_eq!(rule_from_component(&comp, 7).unwrap().specificity, (0, 0, 1));
    }

    #[test]
    fn token_refs_resolve_on_apply_and_switch_without_rebuilding() {
        assert_eq!(parse_token_ref("var(--primary)"), Some("primary"));
        assert_eq!(parse_token_ref("var(--bar-bg)"), Some("bar-bg"));
        assert!(parse_token_ref("var(--bad token)").is_none());
        assert!(parse_token_ref("#409EFF").is_none());

        let mut t = parse_layout(r##"
            Style { selector: ".btn" background-color: "var(--primary)" hover-color: "var(--on-primary)" }
            Button { class: "btn" text: "查询" }
        "##);
        let rules = extract_style_blocks(&mut t, 0);
        assert_eq!(rules.len(), 1, "带 token 的规则应被登记");
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);

        let mut blue = StyleTokens::new();
        blue.insert("primary".into(), "#409EFF".into());
        blue.insert("on-primary".into(), "#ffffff".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &blue);
        assert_eq!(get(&t[0], "background-color"), Some("#409EFF"));
        assert_eq!(t[0].hover_attributes.get("color").map(attr_value_repr).as_deref(), Some("#ffffff"));

        let mut green = StyleTokens::new();
        green.insert("primary".into(), "#18A058".into());
        green.insert("on-primary".into(), "#f0fff5".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &green);
        assert_eq!(get(&t[0], "background-color"), Some("#18A058"), "token 切换应重放");
        assert_eq!(t[0].hover_attributes.get("color").map(attr_value_repr).as_deref(), Some("#f0fff5"));
        assert!(!current_style_values(&t[0]).contains_key("text"), "text 不得出现在样式值里");
        assert_eq!(t[0].attributes.get("text").map(attr_value_repr).as_deref(), Some("查询"));
        assert_eq!(
            current_style_values(&t[0]).get("hover-color").map(String::as_str),
            Some("#f0fff5"),
            "重放 diff 必须产出规范样式键，才能被 widget_attr_for_style_prop 映射到 hover-text-color"
        );
        assert_eq!(widget_attr_for_style_prop("hover-color"), "hover-text-color");
        assert_eq!(widget_attr_for_style_prop("active-background-color"), "active-bg-color");
    }

    #[test]
    fn inline_token_refs_expand_and_replay() {
        let mut t = parse_layout(r##"
            Style { selector: ".btn" background-color: "var(--primary)" }
            Button { class: "btn" color: "var(--danger)" :clicked { background-color: "var(--primary-light)" } }
        "##);
        let rules = extract_style_blocks(&mut t, 0);
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);

        let mut blue = StyleTokens::new();
        blue.insert("primary".into(), "#409EFF".into());
        blue.insert("primary-light".into(), "#d9ecff".into());
        blue.insert("danger".into(), "#F56C6C".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &blue);
        assert_eq!(get(&t[0], "background-color"), Some("#409EFF"));
        assert_eq!(get(&t[0], "color"), Some("#F56C6C"), "inline token 应展开");
        assert_eq!(t[0].clicked_attributes.get("background-color").map(attr_value_repr).as_deref(), Some("#d9ecff"));

        let mut green = StyleTokens::new();
        green.insert("primary".into(), "#18A058".into());
        green.insert("primary-light".into(), "#d3efdf".into());
        green.insert("danger".into(), "#D9534F".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &green);
        assert_eq!(get(&t[0], "background-color"), Some("#18A058"));
        assert_eq!(get(&t[0], "color"), Some("#D9534F"), "inline token 应随皮肤重放");
        assert_eq!(t[0].clicked_attributes.get("background-color").map(attr_value_repr).as_deref(), Some("#d3efdf"));
    }

    #[test]
    fn tint_is_a_style_prop_and_follows_tokens() {
        let (mut t, rules) = parse_rules(r##"
            Style { selector: ".skin-accent-icon" tint: "var(--primary)" }
            Image { class: "skin-accent-icon" src: "assets/image/info_blue.png" }
        "##);
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);
        let mut blue = StyleTokens::new();
        blue.insert("primary".into(), "#409EFF".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &blue);
        assert_eq!(get(&t[0], "tint"), Some("#409EFF"));
        assert_eq!(get(&t[0], "src"), Some("assets/image/info_blue.png"));
        let mut purple = StyleTokens::new();
        purple.insert("primary".into(), "#7C5CE0".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &purple);
        assert_eq!(get(&t[0], "tint"), Some("#7C5CE0"));
    }

    /// advice §9：`Style` 支持 `[data-status=ok]` / `[selected=true]` 数据属性选择器，
    /// 状态码与方法枚举只输出语义值，颜色映射全部留在声明式样式层。
    #[test]
    fn attribute_selector_matches_data_and_state_attrs() {
        let (mut t, rules) = parse_rules(r##"
            Style { selector: ".status-pill[data-status=ok]" color: "#18A058" background-color: "#e8f8ef" }
            Style { selector: "Button[selected=true]" background-color: "var(--primary)" }
            HLayout { data-status: "ok" Label { class: "status-pill" data-status: "ok" text: "200" }
                Label { class: "status-pill" data-status: "error" text: "500" }
                Button { selected: true text: "蓝" }
            }
        "##);
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);
        let mut tokens = StyleTokens::new();
        tokens.insert("primary".into(), "#409EFF".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &tokens);
        let root = &t[0];
        assert_eq!(get(&root.children[0], "color"), Some("#18A058"));
        assert_eq!(get(&root.children[0], "background-color"), Some("#e8f8ef"));
        assert_eq!(get(&root.children[1], "color"), None, "status=error 不得命中 ok 规则");
        assert_eq!(get(&root.children[2], "background-color"), Some("#409EFF"));
        // 祖先属性选择器也被支持
        let (mut t2, rules2) = parse_rules(r##"
            Style { selector: "[data-theme=dark] .card" background-color: "#1f2430" }
            VLayout { data-theme: "dark" VLayout { class: "card" } }
        "##);
        let mut snap2 = InlineStyleSnapshot::new();
        capture_inline_styles(&t2, &mut snap2);
        apply_styles_with_tokens(&mut t2, &rules2, None, &snap2, &tokens);
        assert_eq!(get(&t2[0].children[0], "background-color"), Some("#1f2430"));
    }

    /// advice §2：Style 规则里声明 `!important` 的样式压过普通 inline 颜色，且随 token 重放。
    #[test]
    fn important_style_rule_overrides_inline_and_replays_tokens() {
        let (mut t, rules) = parse_rules(r##"
            Style { selector: ".brand" background-color: "var(--primary) !important" }
            Button { class: "brand" background-color: "#ff0000" }
        "##);
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);
        let mut tokens = StyleTokens::new();
        tokens.insert("primary".into(), "#409EFF".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &tokens);
        assert_eq!(get(&t[0], "background-color"), Some("#409EFF"));
        tokens.insert("primary".into(), "#18A058".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &tokens);
        assert_eq!(get(&t[0], "background-color"), Some("#18A058"), "!important 也须随换肤重放");
    }

    #[test]
    fn sync_baked_styles_copies_only_style_attrs() {
        let mut live = parse_layout(r##"Button { text: "删除" class: "skin-danger" color: "#F56C6C" }"##);
        let mut styled = parse_layout(r##"Button { text: "删除" class: "skin-danger" color: "#D9534F" }"##);
        styled[0].hover_attributes.insert("color".into(), AttrValue::Color("#e5736f".into()));
        sync_baked_styles(&mut live, &styled);
        assert_eq!(get(&live[0], "color"), Some("#D9534F"));
        assert_eq!(live[0].hover_attributes.get("color").map(attr_value_repr).as_deref(), Some("#e5736f"));
        assert_eq!(live[0].attributes.get("text").map(attr_value_repr).as_deref(), Some("删除"));
        assert_eq!(get(&live[0], "class"), Some("skin-danger"));
    }

    /// advice #54：Repeater 烘出的合成节点须在注入时登记 inline 基线，换肤重放才不会让
    /// class 规则覆盖行数据烘出的 inline `background-color`（皮肤圆点变透明消失）。
    #[test]
    fn synthetic_repeater_node_keeps_baked_inline_over_class_rule() {
        let (mut t, rules) = parse_rules(r##"
            Style { selector: ".skin-skin-dot" background-color: "var(--surface-alt)" }
            HLayout { Button { class: "skin-skin-dot" text: "" } }
        "##);
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);
        let mut tokens = StyleTokens::new();
        tokens.insert("surface-alt".into(), "#f3f7fd".into());

        // 模拟 Repeater 展开：模板克隆换发新 id，把 `background-color: {{bg}}` 烘成字面色，
        // 并由工厂登记合成节点的 inline 基线快照。
        let mut baked = t[0].children[0].clone().assign_new_ids().clone();
        baked.attributes.insert("background-color".into(), AttrValue::String("#2F6FED".into()));
        capture_inline_styles(&[baked.clone()], &mut snap);
        t[0].children = vec![baked];

        apply_styles_with_tokens(&mut t, &rules, None, &snap, &tokens);
        assert_eq!(get(&t[0].children[0], "background-color"), Some("#2F6FED"),
            "Repeater 烘出的 inline 背景色必须压过 class 规则");

        tokens.insert("surface-alt".into(), "#f0f8f3".into());
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &tokens);
        assert_eq!(get(&t[0].children[0], "background-color"), Some("#2F6FED"),
            "连续换肤也不得冲掉合成节点的 inline 背景色");
    }

    /// advice #55：按路径局部重算 `[key=value]` 属性选择器，须保留真实祖先链、
    /// inline 基线与运行期 `{{}}` 样式绑定，且不影响兄弟节点。
    #[test]
    fn apply_styles_at_path_recomputes_attribute_selectors_with_ancestors() {
        let (mut t, rules) = parse_rules(r##"
            Style { selector: ".status-pill" color: "#888888" background-color: "#f0f0f0" }
            Style { selector: ".status-pill[data-status=err]" color: "#F56C6C" background-color: "#fef0f0" }
            Style { selector: "[data-theme=dark] .status-pill" padding: "2px" }
            VLayout { data-theme: "dark"
                HLayout {
                    Label { class: "status-pill" data-status: "ok" text: "200" }
                    Label { class: "status-pill" data-status: "ok" text: "200" }
                }
            }
        "##);
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &StyleTokens::new());
        assert_eq!(get(&t[0].children[0].children[0], "color"), Some("#888888"));

        // 模拟运行期绑定把第一个 pill 的 data-status 回灌成 "err"。
        let path = component_path(&t, t[0].children[0].children[0].id).unwrap();
        component_at_path_mut(&mut t, &path)
            .unwrap()
            .attributes
            .insert("data-status".into(), AttrValue::String("err".into()));
        assert!(apply_styles_at_path_with_tokens(&mut t, &path, &rules, None, &snap, &StyleTokens::new()));

        let pill = component_at_path(&t, &path).unwrap();
        assert_eq!(get(pill, "color"), Some("#F56C6C"), "属性选择器命中 err");
        assert_eq!(get(pill, "background-color"), Some("#fef0f0"));
        assert_eq!(get(pill, "padding"), Some("2px"), "祖先 [data-theme=dark] 后代选择器仍命中");
        assert_eq!(get(&t[0].children[0].children[1], "color"), Some("#888888"), "兄弟节点不受影响");

        // 绑定保护的 inline 样式也不能被局部重放冲掉。
        let path2 = component_path(&t, t[0].children[0].children[1].id).unwrap();
        component_at_path_mut(&mut t, &path2)
            .unwrap()
            .attributes
            .insert("border-color".into(), AttrValue::Interpolation("focus_color".into()));
        assert!(apply_styles_at_path_with_tokens(&mut t, &path2, &rules, None, &snap, &StyleTokens::new()));
        assert!(matches!(
            component_at_path(&t, &path2).unwrap().attributes.get("border-color"),
            Some(AttrValue::Interpolation(s)) if s == "focus_color"
        ));
    }

    /// advice #56：运行期覆盖层驱动属性选择器命中，但绝不改写 `Component.attributes`
    /// 上的 `{{}}` 绑定源；祖先链与换肤重放同样读到覆盖值。
    #[test]
    fn runtime_attr_overrides_match_selectors_without_mutating_bindings() {
        let (mut t, rules) = parse_rules(r##"
            Style { selector: ".status-pill" color: "#888888" }
            Style { selector: ".status-pill[data-status=ok]" color: "#2E7D32" }
            Style { selector: "[data-theme=dark] .status-pill" padding: "2px" }
            VLayout { data-theme: "dark"
                HLayout {
                    Label { class: "status-pill" data-status: {{data_status}} text: "200" }
                    Label { class: "status-pill" data-status: "pending" text: "200" }
                }
            }
        "##);
        let mut snap = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut snap);
        apply_styles_with_tokens(&mut t, &rules, None, &snap, &StyleTokens::new());
        let id = t[0].children[0].children[0].id;
        let path = component_path(&t, id).unwrap();
        assert_eq!(get(component_at_path(&t, &path).unwrap(), "color"), Some("#888888"));

        let mut overrides = RuntimeAttrOverrides::new();
        overrides.entry(id).or_default().insert("data-status".into(), "ok".into());
        assert!(apply_styles_at_path_with_tokens_and_overrides(
            &mut t, &path, &rules, None, &snap, &StyleTokens::new(), &overrides,
        ));
        let pill = component_at_path(&t, &path).unwrap();
        assert_eq!(get(pill, "color"), Some("#2E7D32"), "覆盖层应命中 data-status=ok");
        assert_eq!(get(pill, "padding"), Some("2px"), "祖先属性选择器仍命中");
        assert!(matches!(
            pill.attributes.get("data-status"),
            Some(AttrValue::Interpolation(s)) if s == "data_status"
        ), "绑定源不得被求值字面值冲掉");
        assert_eq!(get(&t[0].children[0].children[1], "color"), Some("#888888"), "兄弟节点不受影响");

        // 整树换肤重放同样消费覆盖层，且组件树中的绑定源保持不变。
        apply_styles_with_tokens_and_overrides(&mut t, &rules, None, &snap, &StyleTokens::new(), &overrides);
        assert_eq!(get(component_at_path(&t, &path).unwrap(), "color"), Some("#2E7D32"));
        assert!(matches!(
            component_at_path(&t, &path).unwrap().attributes.get("data-status"),
            Some(AttrValue::Interpolation(s)) if s == "data_status"
        ));
    }

    /// advice #57：Repeater 合成节点登记 inline 基线时，只保留母版真正的 inline 与
    /// `{{}}` 烘出的行数据色；解析期 Style 规则烘进模板的默认色不得固化成 inline。
    #[test]
    fn synthetic_inline_baseline_excludes_baked_class_defaults() {
        let (mut t, rules) = parse_rules(r##"
            Style { selector: ".hist-method" color: "#888888" }
            Style { selector: ".hist-method[data-method=GET]" color: "#2E7D32" }
            HLayout {
                Label { class: "hist-method" data-method: {{method}} text: {{method}} background-color: "{{bg}}" }
            }
        "##);
        let mut baseline = InlineStyleSnapshot::new();
        capture_inline_styles(&t, &mut baseline);
        apply_styles_with_tokens(&mut t, &rules, None, &baseline, &StyleTokens::new());
        let template = t[0].children[0].clone();
        assert_eq!(get(&template, "color"), Some("#888888"), "模板母版已烘入 class 默认色");

        let mut skeleton = template.clone();
        skeleton.assign_new_ids();
        let mut synthetic = skeleton.clone();
        synthetic.attributes.insert("data-method".into(), AttrValue::String("GET".into()));
        synthetic.attributes.insert("text".into(), AttrValue::String("GET".into()));
        synthetic.attributes.insert("background-color".into(), AttrValue::String("#E8F5E9".into()));
        let mut additions = InlineStyleSnapshot::new();
        capture_synthetic_inline_styles(Some(&template), &skeleton, &synthetic, &baseline, &mut additions);
        // 重新合成的树按新基线重跑规则：属性选择器命中绿色，行数据烘出的 inline 背景色守住。
        skeleton = synthetic.clone();
        apply_styles_with_tokens_and_overrides(
            std::slice::from_mut(&mut skeleton), &rules, None, &additions, &StyleTokens::new(),
            &RuntimeAttrOverrides::new(),
        );
        assert_eq!(get(&skeleton, "color"), Some("#2E7D32"), "解析期烘入的默认灰不应压住 [data-method=GET]");
        assert_eq!(get(&skeleton, "background-color"), Some("#E8F5E9"), "行数据烘出的 inline 色仍恒胜");
    }
}
