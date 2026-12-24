//! 运行期样式表注册表与换肤 token 表（M34·T1 / T2，金标见 `documents/zh/style.md`）。
//!
//! - 解析缓存首次装载 `.ui` 时，[`extract_dsl_styles`] 摘除所有 `Style` 块并登记规则；
//! - [`apply_to_tree`] 先还原该组件原始 inline 样式属性，再按 `(#id, .class, tag)` 优先级 +
//!   文档顺序（同层后者胜）把规则烘进组件树，同时把 `var(--token)` 展开为 [`style_tokens`] 的当前值；
//! - [`set_style_tokens`] 是**唯一推荐的换肤入口**：替换 token 表后，对**已建视图**重放样式属性
//!   并请求全量重绘（不重建 widget，故输入 / 滚动 / 分页状态不丢）。
//!
//! `set_active_group` / `active_group` 与 `Style { group: ... }` 是早期「多份规则分组」方案的历史
//! 遗留，已标记 deprecated；新代码请统一用「一套无分组规则 + 运行期 token 表」。

use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};
use std::sync::RwLock;

use huiyu_gui_ui::tree::style::{
    apply_styles_with_tokens, capture_inline_styles, extract_style_blocks, InlineStyleSnapshot,
    StyleRule, StyleTokens,
};
use huiyu_gui_ui::tree::tokenizer::Component;

/// 全局样式规则表（进程级；按 `(group, selector, props)` 去重，重复解析不叠加）。
/// `group` 仅服务于已弃用的分组机制；现行规则恒为 `None`。
static STYLE_RULES: Lazy<RwLock<Vec<StyleRule>>> = Lazy::new(|| RwLock::new(Vec::new()));

/// 已登记规则的去重键集合。
static RULE_KEYS: Lazy<RwLock<HashSet<String>>> = Lazy::new(|| RwLock::new(HashSet::new()));

/// 每个组件（id 全局唯一）最初的 inline 样式属性，运行期重放幂等性的唯一依据。
static INLINE_STYLES: Lazy<RwLock<InlineStyleSnapshot>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// 已弃用的皮肤分组状态（恒为 `None`，只为兼容 `set_active_group` 公有 API 保留）。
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

/// 把当前样式规则应用到组件树，并按 [`style_tokens`] 展开 `var(--token)`（inline 恒胜，同层后者胜）。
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
#[deprecated(
    note = "样式分组为历史机制，恒为 None；换肤请改用 set_style_tokens 与 var(--token)，将在 0.2.0 移除"
)]
pub fn active_group() -> Option<String> {
    ACTIVE_GROUP.read().unwrap().clone()
}

/// 切换皮肤分组并对所有已建视图重放样式（不重建 widget）。返回分组是否发生变化。
#[deprecated(
    note = "样式分组为历史机制，请改用 set_style_tokens 注册运行期 token 表，将在 0.2.0 移除"
)]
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

/// 替换样式 token 表并刷新所有已建视图（**唯一推荐的换肤入口**，不重建 widget）。
/// 返回 token 表是否发生变化。
///
/// # 换肤契约（改动本函数或重放链路时必须同时满足）
///
/// 1. **声明式样式重放**：`WidgetFactory::reapply_styles_to_live_views` 从 inline 快照重放规则，
///    按规范样式键（含 `:hover` / `:active` / `:pressed` / `:clicked` 伪类）对活控件做属性 diff，
///    并同步自绘组件模板子件。
/// 2. **继承底色刷新**：同一重放流程调用 `widget_trait::refresh_inherited_bg`，按新树重算透明
///    `Button` / `Label` / `Badge` 等子件用于增量帧擦除的祖先纯色；否则顶栏会残留旧皮肤色块。
/// 3. **自绘组件全量重绘**：末尾必须调用 `WidgetFactory::request_full_render_for_all_views`。
///    `Pagination` / `Table` 图标等在 `render()` 里直读 `style_tokens()`、不走声明式重放，
///    即使本轮没有任何属性变化也必须重画，否则停在旧像素。
///
/// 新增自绘组件若使用皮肤色，必须经 `style_tokens()` 取色（或把属性纳入 `STYLE_PROPS`），
/// 由上述契约自动覆盖，不得在组件内另建换肤开关。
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
