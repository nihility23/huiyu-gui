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
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use huiyu_gui_ui::tree::style::{
    apply_styles_with_tokens_and_overrides, capture_inline_styles,
    expand_inline_style_tokens, extract_style_blocks, InlineStyleSnapshot, StyleRule, StyleTokens,
};
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

/// 全局样式规则表（进程级；按 `(group, selector, props)` 去重，重复解析不叠加）。
/// `group` 仅服务于已弃用的分组机制；现行规则恒为 `None`。
static STYLE_RULES: Lazy<RwLock<Vec<StyleRule>>> = Lazy::new(|| RwLock::new(Vec::new()));

/// 已登记规则的去重键集合。
static RULE_KEYS: Lazy<RwLock<HashSet<String>>> = Lazy::new(|| RwLock::new(HashSet::new()));

/// 私有样式规则及其作用域锚点（按 `(scope, group, selector, props)` 去重）。
///
/// 与 [`STYLE_RULES`] 分开存放：私有规则不进入全局表、不泄漏到其他视图或兄弟容器；
/// 应用时按作用域分层叠加到全局规则之上。
static PRIVATE_RULES: Lazy<RwLock<Vec<(StyleRule, StyleScope)>>> =
    Lazy::new(|| RwLock::new(Vec::new()));

/// 已登记私有规则的去重键集合。
static PRIVATE_KEYS: Lazy<RwLock<HashSet<String>>> = Lazy::new(|| RwLock::new(HashSet::new()));

/// 私有 `Style` 块的作用域。
///
/// 锚点用「根组件 `id` + 自顶层的下标路径」而非任意节点 `id`：自定义组件展开会重发
/// 子树 `id`，但根 `id` 与路径不变，故解析缓存与 `reapply_styles_to_live_views` 仍能命中；
/// 根 `id` 同时保证同名路径不会跨 `.ui` 视图串扰。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum StyleScope {
    /// 声明在容器内部的 `Style`：只作用于该容器及其子树。
    Container { root_id: u64, path: Vec<usize> },
    /// 顶层 `Style { private: true }`：只作用于本次 `.ui` 解析出的根组件树（文件私有）。
    FileRoots(Vec<u64>),
}

/// 每个组件（id 全局唯一）最初的 inline 样式属性，运行期重放幂等性的唯一依据。
static INLINE_STYLES: Lazy<RwLock<InlineStyleSnapshot>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// 全部 `[key=value]` 属性选择器涉及的属性键（advice #55）。
/// 运行期 `{{}}` 绑定回灌时据此做零成本过滤：没有属性选择器的视图完全不进入重算路径。
static ATTR_SELECTOR_KEYS: Lazy<RwLock<HashSet<String>>> = Lazy::new(|| RwLock::new(HashSet::new()));

/// 已弃用的皮肤分组状态（恒为 `None`，只为兼容 `set_active_group` 公有 API 保留）。
static ACTIVE_GROUP: Lazy<RwLock<Option<String>>> = Lazy::new(|| RwLock::new(None));

/// 运行期样式 token 表（`var(--name)` 的实际取值），由宿主皮肤色板注册。
static STYLE_TOKENS: Lazy<RwLock<StyleTokens>> = Lazy::new(|| RwLock::new(StyleTokens::new()));

/// token 表版本号：每次 [`set_style_tokens`] 真正替换色板时自增。
///
/// `{{}}` 绑定表达式里可以写 `var(--token)`（如侧栏选中竖条的
/// `{{side_active == index ? "var(--primary)" : "transparent"}}`）。最小绑定重放按「字段值变没变」
/// 跳过未变字段，若 token 换了而字段没换，这些绑定就不会被重新求值，活件停在旧皮肤色。
/// 视图的求值快照据此版本号作废旧 token 绑定，见 `ViewInfo::ensure_attr_index`。
static STYLE_TOKENS_VERSION: AtomicU64 = AtomicU64::new(1);

/// 当前 token 表版本号（供绑定重放判断是否需要作废旧求值快照）。
pub fn style_tokens_version() -> u64 {
    STYLE_TOKENS_VERSION.load(Ordering::Relaxed)
}

/// 主题 token 变更订阅者：每次 [`set_style_tokens`] 真正替换色板后，在重放与全量重绘完成后调用。
///
/// 供业务层对「无法用声明式 `var(--token)` 表达」的派生资源（如预生成徽标、外部画布配色）
/// 做一次集中失效重算，避免把颜色逻辑分散到每个 `on_skin_click` 回调里（advice §10）。
/// 回调在 `STYLE_TOKENS` / `VIEW_REGISTRY` 锁外执行，内部可安全再调 `style_tokens()` 或换肤 API。
static TOKEN_CHANGED_LISTENERS: Lazy<RwLock<Vec<Arc<dyn Fn() + Send + Sync>>>> =
    Lazy::new(|| RwLock::new(Vec::new()));

/// 注册主题 token 变更订阅，返回取消订阅的 guard（Drop 时自动移除）。
pub fn on_style_tokens_changed<F>(f: F) -> StyleTokensListener
where
    F: Fn() + Send + Sync + 'static,
{
    let cb: Arc<dyn Fn() + Send + Sync> = Arc::new(f);
    TOKEN_CHANGED_LISTENERS.write().unwrap().push(cb.clone());
    StyleTokensListener { cb }
}

/// 主题 token 变更订阅句柄；Drop 即注销，避免重复触发。
pub struct StyleTokensListener {
    cb: Arc<dyn Fn() + Send + Sync>,
}

impl Drop for StyleTokensListener {
    fn drop(&mut self) {
        let mut listeners = TOKEN_CHANGED_LISTENERS.write().unwrap();
        listeners.retain(|l| !Arc::ptr_eq(l, &self.cb));
    }
}

/// 当前订阅者数量（诊断 / 单测用）。
pub fn style_tokens_listener_count() -> usize {
    TOKEN_CHANGED_LISTENERS.read().unwrap().len()
}

/// 判断一个 `Style` 块是否声明为私有。
///
/// - 显式 `private: true`（或 `private: "true"` 等真值）⇒ 私有；
/// - 显式 `private: false` / `"global"` ⇒ 全局；
/// - 未写 `private` 时：写在容器内部默认私有，顶层保持历史全局语义。
fn is_private_style(attrs: &HashMap<String, AttrValue>, nested: bool) -> bool {
    match attrs.get("private") {
        Some(AttrValue::Bool(v)) => *v,
        Some(AttrValue::String(s)) => {
            let s = s.trim().to_ascii_lowercase();
            !matches!(s.as_str(), "" | "false" | "0" | "no" | "global")
        }
        Some(AttrValue::Number(n, _)) => *n != 0.0,
        None => nested,
        _ => nested,
    }
}

/// 按文档顺序摘出全部 `Style` 块；`Some(scope)` 表示私有，`None` 表示全局。
///
/// 一次性摘除全部 `Style` 块（含顶层全局块），保证后续兄弟节点的下标路径与最终组件树一致。
fn collect_style_blocks(components: &mut Vec<Component>) -> Vec<(Component, Option<StyleScope>)> {
    fn walk(
        nodes: &mut Vec<Component>,
        root_id: u64,
        path: &[usize],
        root_ids: &[u64],
        out: &mut Vec<(Component, Option<StyleScope>)>,
    ) {
        let mut i = 0;
        while i < nodes.len() {
            if nodes[i].tag == "Style" {
                let nested = !path.is_empty();
                let scope = if is_private_style(&nodes[i].attributes, nested) {
                    Some(if nested {
                        StyleScope::Container { root_id, path: path.to_vec() }
                    } else {
                        StyleScope::FileRoots(root_ids.to_vec())
                    })
                } else {
                    None
                };
                let mut block = nodes.remove(i);
                // `private` 是作用域声明而非样式属性，摘掉后再交给规则提取。
                block.attributes.remove("private");
                out.push((block, scope));
                continue;
            }
            let mut child_path = path.to_vec();
            child_path.push(i);
            let child_root_id = if path.is_empty() { nodes[i].id } else { root_id };
            walk(&mut nodes[i].children, child_root_id, &child_path, root_ids, out);
            i += 1;
        }
    }
    let root_ids: Vec<u64> = components.iter().map(|c| c.id).collect();
    let mut out = Vec::new();
    walk(components, 0, &[], &root_ids, &mut out);
    out
}

/// 摘除组件树中的 `Style` 块并登记规则（去重、保持文档顺序）。
///
/// 私有 `Style` 块（写在容器内部，或显式 `private: true`）单独登记进 `PRIVATE_RULES`，
/// 不进入全局表；其余保持历史全局语义。
pub fn extract_dsl_styles(components: &mut Vec<Component>) {
    let start_order = STYLE_RULES.read().unwrap().len();
    let blocks = collect_style_blocks(components);

    let mut order = start_order;
    let mut new_global = Vec::new();
    let mut new_private = Vec::new();
    for (block, scope) in blocks {
        let mut one = vec![block];
        for rule in extract_style_blocks(&mut one, order) {
            order += 1;
            // advice #55：登记属性选择器键，供运行期 `{{}}` 绑定回灌增量过滤。
            let mut keys = rule.attr_selector_keys();
            if rule.has_class_selector() {
                keys.push("class".to_string());
            }
            if !keys.is_empty() {
                ATTR_SELECTOR_KEYS.write().unwrap().extend(keys);
            }
            match &scope {
                Some(s) => new_private.push((format!("{:?}|{}", s, rule.dedupe_key()), rule, s.clone())),
                None => new_global.push(rule),
            }
        }
    }
    if !new_private.is_empty() {
        let mut keys = PRIVATE_KEYS.write().unwrap();
        let mut rules = PRIVATE_RULES.write().unwrap();
        for (key, rule, scope) in new_private {
            if keys.insert(key) {
                rules.push((rule, scope));
            }
        }
    }
    if !new_global.is_empty() {
        let mut rules = STYLE_RULES.write().unwrap();
        let mut keys = RULE_KEYS.write().unwrap();
        for rule in new_global {
            let key = rule.dedupe_key();
            if keys.insert(key) {
                rules.push(rule);
            }
        }
    }
}

/// 私有规则叠加所需的只读上下文。
struct PrivateApplyCtx<'a> {
    private: &'a [(StyleRule, StyleScope)],
    active: Option<&'a str>,
    snap: &'a InlineStyleSnapshot,
    tokens: &'a StyleTokens,
    overrides: &'a huiyu_gui_ui::tree::style::RuntimeAttrOverrides,
}

/// 在全局规则已应用的基础上，按作用域叠加私有规则（inline 恒胜，同层后者胜）。
fn apply_private_scoped(
    nodes: &mut [Component],
    ctx: &PrivateApplyCtx<'_>,
    inherited: &[&StyleRule],
    root_id: u64,
    path: &[usize],
    is_top_level: bool,
) {
    for (i, c) in nodes.iter_mut().enumerate() {
        let mut child_path = path.to_vec();
        child_path.push(i);
        let child_root_id = if is_top_level { c.id } else { root_id };
        let mut extra: Vec<&StyleRule> = Vec::new();
        for (rule, scope) in ctx.private {
            let hit = match scope {
                StyleScope::FileRoots(ids) => is_top_level && ids.contains(&c.id),
                StyleScope::Container { root_id: rid, path: sp } => {
                    *rid == child_root_id && *sp == child_path
                }
            };
            if hit {
                extra.push(rule);
            }
        }
        if extra.is_empty() {
            apply_private_scoped(
                &mut c.children,
                ctx,
                inherited,
                child_root_id,
                &child_path,
                false,
            );
            continue;
        }
        // 稳定排序保留文档顺序：同优先级时后声明的规则胜出。
        let mut combined = inherited.to_vec();
        combined.extend(extra);
        combined.sort_by_key(|r| r.order);
        let owned: Vec<StyleRule> = combined.iter().map(|r| (*r).clone()).collect();
        apply_styles_with_tokens_and_overrides(std::slice::from_mut(c), &owned, ctx.active, ctx.snap, ctx.tokens, ctx.overrides);
        apply_private_scoped(
            &mut c.children,
            ctx,
            &combined,
            child_root_id,
            &child_path,
            false,
        );
    }
}

/// 把当前样式规则应用到组件树，并按 [`style_tokens`] 展开 `var(--token)`（inline 恒胜，同层后者胜）。
pub fn apply_to_tree(components: &mut [Component]) {
    apply_to_tree_with_overrides(components, &huiyu_gui_ui::tree::style::RuntimeAttrOverrides::new());
}

/// 同上，但选择器匹配优先读取运行期属性覆盖层（advice #56）。
pub fn apply_to_tree_with_overrides(
    components: &mut [Component],
    overrides: &huiyu_gui_ui::tree::style::RuntimeAttrOverrides,
) {
    let rules = STYLE_RULES.read().unwrap().clone();
    let private = PRIVATE_RULES.read().unwrap().clone();
    let tokens = STYLE_TOKENS.read().unwrap().clone();
    if rules.is_empty() && private.is_empty() {
        // 没有 Style 块时也要展开 inline 的 `var(--token)`：业务 .ui（如 path_animation.ui）
        // 可直接写 `background-color: "var(--primary)"`，早退会让控件拿到字面量而解析失败。
        expand_inline_style_tokens(components, &tokens);
        return;
    }
    let active = ACTIVE_GROUP.read().unwrap().clone();
    let snap = INLINE_STYLES.read().unwrap().clone();

    if !rules.is_empty() {
        apply_styles_with_tokens_and_overrides(components, &rules, active.as_deref(), &snap, &tokens, overrides);
    }
    if !private.is_empty() {
        let base: Vec<&StyleRule> = rules.iter().collect();
        let ctx = PrivateApplyCtx {
            private: &private,
            active: active.as_deref(),
            snap: &snap,
            tokens: &tokens,
            overrides,
        };
        apply_private_scoped(components, &ctx, &base, 0, &[], true);
    }
}

/// 当前登记的属性选择器键集合（advice #55；空集合 = 视图无需运行期样式重算）。
pub fn selector_attr_keys() -> HashSet<String> {
    ATTR_SELECTOR_KEYS.read().unwrap().clone()
}

/// 是否登记了带 `[key=value]` 的样式规则。
pub fn has_attribute_selectors() -> bool {
    !ATTR_SELECTOR_KEYS.read().unwrap().is_empty()
}

/// 对组件树中 `path` 指向的节点及其子树重跑样式规则（advice #55）。
///
/// 运行期 `{{}}` 绑定把 `data-status` 等属性回灌后调用本函数，
/// 让 `[key=value]` 选择器按新字面值重新命中；全局规则走带真实祖先链的局部重放，
/// 私有规则按与 [`apply_to_tree`] 相同的路径作用域叠加。inline 基线由 `INLINE_STYLES` 守护。
pub fn reapply_styles_at_path(components: &mut [Component], path: &[usize]) -> bool {
    reapply_styles_at_path_with_overrides(
        components,
        path,
        &huiyu_gui_ui::tree::style::RuntimeAttrOverrides::new(),
    )
}

/// 同上，但选择器匹配优先读取运行期属性覆盖层（advice #56）。
pub fn reapply_styles_at_path_with_overrides(
    components: &mut [Component],
    path: &[usize],
    overrides: &huiyu_gui_ui::tree::style::RuntimeAttrOverrides,
) -> bool {
    if path.is_empty() || !has_attribute_selectors() {
        return false;
    }
    let rules = STYLE_RULES.read().unwrap().clone();
    let private = PRIVATE_RULES.read().unwrap().clone();
    let tokens = STYLE_TOKENS.read().unwrap().clone();
    let active = ACTIVE_GROUP.read().unwrap().clone();
    let snap = INLINE_STYLES.read().unwrap().clone();
    let root_id = components.get(path[0]).map(|c| c.id).unwrap_or(0);
    if !huiyu_gui_ui::tree::style::apply_styles_at_path_with_tokens_and_overrides(
        components,
        path,
        &rules,
        active.as_deref(),
        &snap,
        &tokens,
        overrides,
    ) {
        return false;
    }
    if !private.is_empty() {
        let parent_path = &path[..path.len() - 1];
        let is_top_level = parent_path.is_empty();
        let child_root_id = if is_top_level {
            huiyu_gui_ui::tree::style::component_at_path(components, path)
                .map(|c| c.id)
                .unwrap_or(root_id)
        } else {
            root_id
        };
        let ctx = PrivateApplyCtx {
            private: &private,
            active: active.as_deref(),
            snap: &snap,
            tokens: &tokens,
            overrides,
        };
        let base: Vec<&StyleRule> = rules.iter().collect();
        let mut extra: Vec<&StyleRule> = Vec::new();
        for (rule, scope) in &private {
            let hit = match scope {
                StyleScope::FileRoots(ids) => is_top_level && ids.contains(&child_root_id),
                StyleScope::Container { root_id: rid, path: sp } => *rid == child_root_id && sp == path,
            };
            if hit {
                extra.push(rule);
            }
        }
        let mut inherited = base;
        if !extra.is_empty() {
            inherited.extend(extra);
            inherited.sort_by_key(|r| r.order);
            let owned: Vec<StyleRule> = inherited.iter().map(|r| (*r).clone()).collect();
            if let Some(target) = huiyu_gui_ui::tree::style::component_at_path_mut(components, path) {
                apply_styles_with_tokens_and_overrides(std::slice::from_mut(target), &owned, ctx.active, ctx.snap, ctx.tokens, ctx.overrides);
            }
        }
        if let Some(target) = huiyu_gui_ui::tree::style::component_at_path_mut(components, path) {
            apply_private_scoped(&mut target.children, &ctx, &inherited, child_root_id, path, false);
        }
    }
    true
}

/// 抓拍组件的 inline 样式属性（仅首次；解析缓存未命中时由 `parse_layout_cached` 调用）。
pub fn capture_inline(components: &[Component]) {
    let mut snap = INLINE_STYLES.write().unwrap();
    capture_inline_styles(components, &mut snap);
}

/// advice #57：按「母版原始 inline + 骨架 `{{}}` 样式绑定烘值」为单个 Repeater 合成节点
/// 准备 inline 基线条目，收集到 `out` 后由 [`commit_synthetic_inline`] 统一落盘。
/// 读锁与写锁严格分离，不在持读锁期间写全局表。
pub fn capture_synthetic_inline_into(
    template: Option<&Component>,
    skeleton: &Component,
    synthetic: &Component,
    out: &mut huiyu_gui_ui::tree::style::InlineStyleSnapshot,
) {
    let baseline = INLINE_STYLES.read().unwrap();
    huiyu_gui_ui::tree::style::capture_synthetic_inline_styles(
        template, skeleton, synthetic, &baseline, out,
    );
}

/// 把本轮 Repeater 展开攒下的合成节点 inline 基线一次性并入全局快照。
///
/// 合成节点按 index 复用骨架时 id 不变、但当轮烘值可能已变（如 `opacity: {{alpha}}`），
/// 故同 id 必须**覆盖**为当轮基线，不能像解析期那样「仅首次登记」——否则全树样式重放
/// 会按上一轮的 inline 基线把新烘值还原回去。
pub fn commit_synthetic_inline(additions: &huiyu_gui_ui::tree::style::InlineStyleSnapshot) {
    if additions.is_empty() {
        return;
    }
    let mut snap = INLINE_STYLES.write().unwrap();
    for (id, inline) in additions {
        snap.insert(*id, inline.clone());
    }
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
        STYLE_TOKENS_VERSION.fetch_add(1, Ordering::Relaxed);
    }
    crate::ui::widget_factory::WidgetFactory::reapply_styles_to_live_views();
    // 含 `var(--token)` 的 `{{}}` 绑定同样要随换肤重求值：字段没变但 token 变了。
    crate::ui::widget_factory::WidgetFactory::invalidate_token_binding_stamps();
    // 分页 / 表格图标等自绘组件不走 DSL Style 规则重放，但会在 render() 里读 token；
    // 即使本轮没有任何声明式属性变化，也要请一次全量重绘，否则切肤后它们停在旧像素。
    crate::ui::widget_factory::WidgetFactory::request_full_render_for_all_views();
    // 锁外通知主题订阅者（回调内可安全再读 token 或请求重绘）。
    let listeners = TOKEN_CHANGED_LISTENERS.read().unwrap().clone();
    for cb in listeners {
        cb();
    }
    true
}

/// 样式表是进程级全局表，跨模块单测共用这把串行锁，避免 `clear_all()` 互相踩踏。
#[cfg(test)]
pub(crate) static TEST_SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 当前登记的规则数（诊断 / 单测用）。
pub fn rule_count() -> usize {
    STYLE_RULES.read().unwrap().len()
}

/// 清空样式表与快照（仅单测用）。
#[cfg(test)]
pub fn clear_all() {
    STYLE_RULES.write().unwrap().clear();
    RULE_KEYS.write().unwrap().clear();
    PRIVATE_RULES.write().unwrap().clear();
    PRIVATE_KEYS.write().unwrap().clear();
    INLINE_STYLES.write().unwrap().clear();
    ATTR_SELECTOR_KEYS.write().unwrap().clear();
    *ACTIVE_GROUP.write().unwrap() = None;
    STYLE_TOKENS.write().unwrap().clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsl_styles_register_dedupe_and_apply_to_tree() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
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

    /// 没有 Style 块时 `apply_to_tree` 仍须展开 inline `var(--token)`。
    /// 对应 `path_animation.ui` 的移动块按钮：它不 Include 任何 Style，
    /// 早退会让 `background-color: "var(--primary)"` 以字面量下发、解析失败变白底白字。
    #[test]
    fn apply_to_tree_without_style_rules_expands_inline_tokens() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        set_style_tokens(
            [("primary".into(), "#7a4fe8".into()), ("surface".into(), "#ffffff".into())]
                .into_iter()
                .collect(),
        );
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"VLayout { Button { background-color: "var(--primary)" color: "var(--surface)" } }"#,
        );
        capture_inline(&c);
        apply_to_tree(&mut c);
        let b = &c[0].children[0];
        assert_eq!(bg(b).as_deref(), Some("#7a4fe8"));
        assert_eq!(
            b.attributes.get("color").map(huiyu_gui_ui::tree::style::attr_value_repr).as_deref(),
            Some("#ffffff")
        );
        clear_all();
    }

    fn bg(c: &Component) -> Option<String> {
        c.attributes
            .get("background-color")
            .map(huiyu_gui_ui::tree::style::attr_value_repr)
    }

    fn find_tag<'a>(nodes: &'a [Component], tag: &str) -> Option<&'a Component> {
        nodes.iter().find(|c| c.tag == tag).or_else(|| {
            nodes.iter().find_map(|c| find_tag(&c.children, tag))
        })
    }

    /// 写在容器内部的 `Style` 默认私有：只作用于该容器及子树，不泄漏到兄弟容器。
    #[test]
    fn nested_style_is_private_to_its_container() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            VLayout {
                Style { selector: "Button.primary" background-color: "#111111" }
                Button { class: "primary" text: "inside" }
            }
            HLayout {
                Button { class: "primary" text: "outside" }
            }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 0, "私有规则不得进入全局表");
        apply_to_tree(&mut c);
        let inside = find_tag(&c[0].children, "Button").unwrap();
        let outside = find_tag(&c[1].children, "Button").unwrap();
        assert_eq!(bg(inside).as_deref(), Some("#111111"));
        assert_eq!(bg(outside), None, "兄弟容器内的 Button 不得被私有规则命中");
        clear_all();
    }

    /// 私有规则也遵循 inline > #id > .class > tag 与同层后者胜。
    #[test]
    fn private_style_participates_in_cascade() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            Style { selector: "Button" background-color: "#000000" }
            VLayout {
                Style { selector: "Button" background-color: "#111111" }
                Style { selector: ".primary" background-color: "#222222" }
                Button { class: "primary" text: "a" }
                Button { id: "ok" class: "primary" text: "b" }
                Button { background-color: "#999999" text: "c" }
            }
            Button { text: "outside" }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 1, "重复解析不得叠加全局规则");
        apply_to_tree(&mut c);
        let buttons: Vec<&Component> = c[0].children.iter().filter(|x| x.tag == "Button").collect();
        assert_eq!(bg(buttons[0]).as_deref(), Some("#222222"));
        assert_eq!(bg(buttons[1]).as_deref(), Some("#222222"));
        assert_eq!(bg(buttons[2]).as_deref(), Some("#999999"), "inline 恒胜");
        assert_eq!(bg(&c[1]).as_deref(), Some("#000000"), "全局规则仍生效");
        clear_all();
    }

    /// 显式 `private: false` 让嵌套 Style 回归全局语义。
    #[test]
    fn explicit_private_false_keeps_nested_style_global() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            VLayout {
                Style { private: false selector: "Button" background-color: "#333333" }
            }
            HLayout { Button {} }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 1);
        apply_to_tree(&mut c);
        assert_eq!(bg(find_tag(&c[1].children, "Button").unwrap()).as_deref(), Some("#333333"));
        clear_all();
    }

    /// 顶层 `private: true` 是文件私有：只影响本次 `.ui` 的根树，不泄漏到其他视图。
    #[test]
    fn top_level_private_style_is_file_scoped() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            Style { private: true selector: "Button" background-color: "#444444" }
            VLayout { Button {} }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 0);
        apply_to_tree(&mut c);
        assert_eq!(bg(find_tag(&c[0].children, "Button").unwrap()).as_deref(), Some("#444444"));

        let other = huiyu_gui_ui::tree::tokenizer::parse_layout(r#"VLayout { Button {} }"#);
        let mut other = other;
        capture_inline(&other);
        apply_to_tree(&mut other);
        assert_eq!(bg(find_tag(&other[0].children, "Button").unwrap()), None,
            "文件私有规则不得泄漏到其他 .ui 树");
        clear_all();
    }

    /// 容器私有规则按「根 id + 路径」隔离，同结构的其他 `.ui` 树不得命中。
    #[test]
    fn container_private_style_does_not_leak_across_views() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            VLayout { Style { selector: "Button" background-color: "#555555" } Button {} }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        apply_to_tree(&mut c);
        assert_eq!(bg(find_tag(&c[0].children, "Button").unwrap()).as_deref(), Some("#555555"));

        let mut other = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&other);
        apply_to_tree(&mut other);
        assert_eq!(bg(find_tag(&other[0].children, "Button").unwrap()), None,
            "同路径但不同根 id 的视图不得命中私有规则");
        clear_all();
    }

    /// 启动期 token 晚于 `.ui` 解析安装时，缓存命中重放仍须展开 `var(--token)`（advice §1）。
    #[test]
    fn late_token_install_expands_on_cached_tree_replay() {
        let _g = TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"Style { selector: ".brand" background-color: "var(--primary)" } VLayout { class: "brand" }"##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        apply_to_tree(&mut c);
        assert_eq!(bg(&c[0]).as_deref(), Some("var(--primary)"), "未装 token 时保留原文");

        let prev = style_tokens();
        let mut tokens = StyleTokens::new();
        tokens.insert("primary".into(), "#18A058".into());
        set_style_tokens(tokens);
        apply_to_tree(&mut c);
        assert_eq!(bg(&c[0]).as_deref(), Some("#18A058"), "后装 token 重放即展开");
        set_style_tokens(prev);
        clear_all();
    }

    /// 主题 token 变更订阅：换肤后集中通知一次，取消订阅后不再触发（advice §10）。
    #[test]
    fn token_change_listener_notifies_and_unsubscribes() {
        let _g = TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let prev = style_tokens();
        let base = style_tokens_listener_count();
        let hits = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let h2 = hits.clone();
        let listener = on_style_tokens_changed(move || { h2.fetch_add(1, std::sync::atomic::Ordering::Relaxed); });
        let mut tokens = StyleTokens::new();
        tokens.insert("primary".into(), "#409EFF".into());
        set_style_tokens(tokens.clone());
        assert_eq!(hits.load(std::sync::atomic::Ordering::Relaxed), 1);
        set_style_tokens(tokens.clone());
        assert_eq!(hits.load(std::sync::atomic::Ordering::Relaxed), 1, "token 未变不通知");
        tokens.insert("primary".into(), "#7C5CE0".into());
        set_style_tokens(tokens);
        assert_eq!(hits.load(std::sync::atomic::Ordering::Relaxed), 2);
        drop(listener);
        assert_eq!(style_tokens_listener_count(), base, "Drop 后应注销");
        set_style_tokens(StyleTokens::new());
        assert_eq!(hits.load(std::sync::atomic::Ordering::Relaxed), 2);
        set_style_tokens(prev);
    }
}
