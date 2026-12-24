//! 运行期样式表注册表与换肤分组（M34·T1 / T2，金标见 `documents/zh/style.md`）。
//!
//! - 解析缓存首次装载 `.ui` 时，[`extract_dsl_styles`] 摘除所有 `Style` 块并登记规则；
//! - [`apply_to_tree`] 先还原该组件原始 inline 样式属性，再按 `(#id, .class, tag)` 优先级 +
//!   文档顺序（同层后者胜）把当前启用分组的规则烘进组件树；
//! - [`set_active_group`] 切换皮肤分组后，由 `WidgetFactory::reapply_styles_to_live_views`
//!   对**已建视图**重放样式属性（不重建 widget）。

use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};
use std::sync::RwLock;

use huiyu_gui_ui::tree::style::{
    apply_styles_with_tokens, capture_inline_styles, extract_style_blocks, InlineStyleSnapshot,
    StyleRule, StyleTokens,
};
use huiyu_gui_ui::tree::tokenizer::Component;

/// 全局样式规则表（进程级；按 `(group, selector, props)` 去重，重复解析不叠加）。
static STYLE_RULES: Lazy<RwLock<Vec<StyleRule>>> = Lazy::new(|| RwLock::new(Vec::new()));

/// 已登记规则的去重键集合。
static RULE_KEYS: Lazy<RwLock<HashSet<String>>> = Lazy::new(|| RwLock::new(HashSet::new()));

/// 每个组件（id 全局唯一）最初的 inline 样式属性，运行期重放幂等性的唯一依据。
static INLINE_STYLES: Lazy<RwLock<InlineStyleSnapshot>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// 当前启用的皮肤分组（`None` = 仅无 group 的默认规则）。
static ACTIVE_GROUP: Lazy<RwLock<Option<String>>> = Lazy::new(|| RwLock::new(None));

/// 运行期样式 token 表（`var(--name)` 的实际取值），由宿主皮肤色板注册。
static STYLE_TOKENS: Lazy<RwLock<StyleTokens>> = Lazy::new(|| RwLock::new(StyleTokens::new()));

/// 摘除组件树中的 `Style` 块并登记规则（去重、保持文档顺序）。
pub fn extract_dsl_styles(components: &mut Vec<Component>) {
    let start_order = STYLE_RULES.read().unwrap().len();
    let new_rules = extract_style_blocks(components, start_order);
    if new_rules.is_empty() {
        return;
    }
    let mut rules = STYLE_RULES.write().unwrap();
    let mut keys = RULE_KEYS.write().unwrap();
    for rule in new_rules {
        let key = rule.dedupe_key();
        if keys.insert(key) {
            rules.push(rule);
        }
    }
}

/// 把当前启用分组的样式规则应用到组件树（inline 恒胜，同层后者胜）。
pub fn apply_to_tree(components: &mut [Component]) {
    let rules = STYLE_RULES.read().unwrap().clone();
    if rules.is_empty() {
        return;
    }
    let active = ACTIVE_GROUP.read().unwrap().clone();
    let snap = INLINE_STYLES.read().unwrap().clone();
    let tokens = STYLE_TOKENS.read().unwrap().clone();
    apply_styles_with_tokens(components, &rules, active.as_deref(), &snap, &tokens);
}

/// 抓拍组件的 inline 样式属性（仅首次；解析缓存未命中时由 `parse_layout_cached` 调用）。
pub fn capture_inline(components: &[Component]) {
    let mut snap = INLINE_STYLES.write().unwrap();
    capture_inline_styles(components, &mut snap);
}

/// 当前启用的皮肤分组。
pub fn active_group() -> Option<String> {
    ACTIVE_GROUP.read().unwrap().clone()
}

/// 切换皮肤分组并对所有已建视图重放样式（不重建 widget）。返回分组是否发生变化。
pub fn set_active_group(group: Option<&str>) -> bool {
    let next = group.filter(|s| !s.trim().is_empty()).map(|s| s.to_string());
    {
        let mut active = ACTIVE_GROUP.write().unwrap();
        if *active == next {
            return false;
        }
        *active = next;
    }
    crate::ui::widget_factory::WidgetFactory::reapply_styles_to_live_views();
    true
}

/// 当前样式 token 表快照。
pub fn style_tokens() -> StyleTokens {
    STYLE_TOKENS.read().unwrap().clone()
}

/// 替换样式 token 表并对所有已建视图重放样式（不重建 widget）。返回 token 表是否发生变化。
pub fn set_style_tokens(tokens: StyleTokens) -> bool {
    {
        let mut current = STYLE_TOKENS.write().unwrap();
        if *current == tokens {
            return false;
        }
        *current = tokens;
    }
    crate::ui::widget_factory::WidgetFactory::reapply_styles_to_live_views();
    // 分页 / 表格图标等自绘组件不走 DSL Style 规则重放，但会在 render() 里读 token；
    // 即使本轮没有任何声明式属性变化，也要请一次全量重绘，否则切肤后它们停在旧像素。
    crate::ui::widget_factory::WidgetFactory::request_full_render_for_all_views();
    true
}

/// 当前登记的规则数（诊断 / 单测用）。
pub fn rule_count() -> usize {
    STYLE_RULES.read().unwrap().len()
}

/// 清空样式表与快照（仅单测用）。
#[cfg(test)]
pub fn clear_all() {
    STYLE_RULES.write().unwrap().clear();
    RULE_KEYS.write().unwrap().clear();
    INLINE_STYLES.write().unwrap().clear();
    *ACTIVE_GROUP.write().unwrap() = None;
    STYLE_TOKENS.write().unwrap().clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsl_styles_register_dedupe_and_apply_to_tree() {
        clear_all();
        let dsl = r##"Style { selector: "Button.primary" background-color: "#409EFF" }
            VLayout { Button { class: "primary" } }"##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 1);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 1, "重复解析不得叠加规则");
        assert_eq!(c.len(), 1, "Style 块应摘除");
        apply_to_tree(&mut c);
        let b = &c[0].children[0];
        assert_eq!(
            b.attributes.get("background-color").map(huiyu_gui_ui::tree::style::attr_value_repr).as_deref(),
            Some("#409EFF"),
            "got {:?}",
            b.attributes.get("background-color")
        );
        clear_all();
    }
}
