//! UI 解析缓存与增量更新模块
//!
//! 提供三个核心能力：
//! 1. 解析缓存：避免同一 UI 内容重复解析
//! 2. 组件树 Diff：比较新旧组件树，识别变化
//! 3. 增量更新：只重建变化的子树，保留未变化组件的状态

use std::collections::HashMap;
use std::sync::RwLock;
use once_cell::sync::Lazy;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};

// ======================== 1. 解析缓存 ========================

/// 解析缓存条目
struct CacheEntry {
    /// UI 内容的哈希值（快速判断是否变化）
    content_hash: u64,
    /// 解析结果
    components: Vec<Component>,
}

/// 全局解析缓存：UI 名称 -> 缓存条目
static PARSE_CACHE: Lazy<RwLock<HashMap<String, CacheEntry>>> = Lazy::new(|| {
    RwLock::new(HashMap::new())
});

/// 计算 UI 内容的快速哈希
fn content_hash(content: &str) -> u64 {
    use std::hash::Hasher;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&content, &mut hasher);
    hasher.finish()
}

/// 带缓存的解析：如果内容未变化则返回缓存的组件树
///
/// 返回 (components, was_cached)
pub fn parse_layout_cached(ui_name: &str, content: &str) -> (Vec<Component>, bool) {
    let hash = content_hash(content);

    // 先尝试读缓存（克隆在锁内完成，下面的回报不再持缓存锁）
    let cached = {
        let cache = PARSE_CACHE.read().unwrap();
        cache
            .get(ui_name)
            .filter(|entry| entry.content_hash == hash)
            .map(|entry| entry.components.clone())
    };
    if let Some(mut components) = cached {
        // 缓存保存的是「已摘 Style 块、未烘样式」的原始树；命中时按当前皮肤分组重放一次，
        // 才能与首次装载及运行期换肤保持同一口径。
        crate::ui::style_sheet::apply_to_tree(&mut components);
        // 命中也要重新回报 DSL 声明：同一 `.ui` 第二次装载（如 `navigate_to_view`
        // 另开一对话框窗）可能只剩本分支跑到，不能只依赖首次解析的副作用。
        crate::ui::persistent_layer::declare_dsl_retention(ui_name, &components);
        return (components, true);
    }

    // 缓存未命中或内容已变化，执行解析
    let mut components = huiyu_gui_ui::tree::tokenizer::parse_layout(content);

    // M34·T1/T2：先抓拍 inline 样式基线，再摘除 Style 块登记规则、按当前皮肤分组烘进树。
    // 必须在缓存写入之前做，缓存里存的是「原始 inline 树」，运行期换肤才有幂等重放的起点。
    crate::ui::style_sheet::capture_inline(&components);
    crate::ui::style_sheet::extract_dsl_styles(&mut components);
    crate::ui::style_sheet::apply_to_tree(&mut components);

    // 提取并注册 DSL 中声明的 `Theme { ... }` 块（顶层），并从组件树移除，
    // 使主题声明不会进入后续布局/构建。注册后的主题存入全局注册表，可在任意视图按名切换。
    crate::theme::extract_dsl_themes(&mut components);

    // 提取并注册顶层 `Component { name: "X" ... }` 自定义组件模板并从树摘除。
    // 注册表是进程级静态，缓存命中早返回时不重跑本行——首次解析已把定义落入全局表，
    // 后续命中只需使用（缓存的 components 已不含定义块）。
    crate::ui::component_registry::extract_dsl_component_defs(&mut components);

    // 布局前把自定义 tag 展开为模板克隆内联子树（形参替换、id 换发）。
    // 展开后缓存的是“已展开”的树，命中时直接拿到实例子树（自定义 tag 已不存在）。
    crate::ui::component_registry::expand_custom_components(&mut components);

    // Form 级配置（`label-width`/`label-position`/`inline`/`show-message`/
    // `hide-required-asterisk`）下沉到直接子 `FormItem`（修法落点）：本 pass 必须
    // **在 locate 之前**生效才会改变布局，而 `locate` 由各家调用点各自发起——平台建窗
    // （`locate_multi_window`）、原地导航 / 热重载 / 常驻层都从这里拿树后自己定位，
    // 逐个入口补调用正是历史上漏 sites 的根因（主根因同型）。本函数是全仓唯一同时握着
    // 「来源 `ui_name`」与「已解析 DSL 树」的口子 ⇒ 把下沉放在这里、缓存**已下沉**的树，
    // 任何重新取树的站点都天然带着它、且严格早于任何 locate。
    // pass 自身用 `entry(...).or_insert` 只补空位 ⇒ 幂等，重复装载不会叠加污染。
    huiyu_gui_ui::tree::locate::propagate_form_attrs(&mut components);

    // 更新缓存
    {
        let mut cache = PARSE_CACHE.write().unwrap();
        cache.insert(ui_name.to_string(), CacheEntry {
            content_hash: hash,
            components: components.clone(),
        });
    }

    // `Window` 根上的常驻层开关（`persistent-layer: none` / `dialog: true`）
    // 在**这里**入库——本函数是全仓唯一同时拿着「来源 `ui_name`」与「已解析 DSL 树」的口子（四端
    // `load_ui` 与 `navigate_to_view` 都走它），故声明能按内容界面名生效、业务不必持有 window_id。
    crate::ui::persistent_layer::declare_dsl_retention(ui_name, &components);

    (components, false)
}

/// 清除指定 UI 的缓存
pub fn invalidate_cache(ui_name: &str) {
    let mut cache = PARSE_CACHE.write().unwrap();
    cache.remove(ui_name);
}

/// 清除所有缓存
pub fn clear_cache() {
    let mut cache = PARSE_CACHE.write().unwrap();
    cache.clear();
}

// ======================== 2. 组件树 Diff ========================

/// 组件变化类型
#[derive(Debug, Clone, PartialEq)]
pub enum ComponentChange {
    /// 组件未变化
    Unchanged,
    /// 组件属性变化（标签相同，属性不同）
    AttributesChanged {
        old_attrs: HashMap<String, AttrValue>,
        new_attrs: HashMap<String, AttrValue>,
    },
    /// 子组件变化
    ChildrenChanged,
    /// 组件被替换（标签不同）
    Replaced {
        old_tag: String,
        new_tag: String,
    },
    /// 新增组件
    Added,
    /// 删除组件
    Removed,
}

/// Diff 结果
#[derive(Debug, Clone)]
pub struct DiffResult {
    /// 变化类型
    pub change: ComponentChange,
    /// 子组件的 diff 结果
    pub children: Vec<DiffResult>,
}

impl DiffResult {
    /// 是否有任何变化
    pub fn has_changes(&self) -> bool {
        self.change != ComponentChange::Unchanged
            || self.children.iter().any(|c| c.has_changes())
    }

    /// 收集所有变化的组件 ID
    #[allow(clippy::only_used_in_recursion)] // 公共遍历入口，预留 ID 收集参数
    pub fn collect_changed_ids(&self, ids: &mut Vec<u64>) {
        if self.change != ComponentChange::Unchanged {
            // 需要从外部传入 ID，这里只标记有变化
        }
        for child in &self.children {
            child.collect_changed_ids(ids);
        }
    }
}

/// 比较两个属性 Map 是否相同
fn attrs_equal(a: &HashMap<String, AttrValue>, b: &HashMap<String, AttrValue>) -> bool {
    if a.len() != b.len() {
        return false;
    }
    for (key, val_a) in a {
        if let Some(val_b) = b.get(key) {
            if !attr_values_equal(val_a, val_b) {
                return false;
            }
        } else {
            return false;
        }
    }
    true
}

/// 比较两个属性值是否相同
fn attr_values_equal(a: &AttrValue, b: &AttrValue) -> bool {
    match (a, b) {
        (AttrValue::Number(na, ua), AttrValue::Number(nb, ub)) => {
            na.to_bits() == nb.to_bits() && ua == ub
        }
        (AttrValue::String(sa), AttrValue::String(sb)) => sa == sb,
        (AttrValue::Color(ca), AttrValue::Color(cb)) => ca == cb,
        (AttrValue::Url(ua), AttrValue::Url(ub)) => ua == ub,
        (AttrValue::MatchParent, AttrValue::MatchParent) => true,
        (AttrValue::WrapContent, AttrValue::WrapContent) => true,
        (AttrValue::Weight(wa), AttrValue::Weight(wb)) => wa == wb,
        (AttrValue::Interpolation(ia), AttrValue::Interpolation(ib)) => ia == ib,
        // 必补此臂。落到尾部 `_ => false` 会让「同一个表达式没改」也被热重载 diff
        // 判定为属性变化 ⇒ 每轮都无谓整树重建。
        (AttrValue::Expression(ea), AttrValue::Expression(eb)) => ea == eb,
        (AttrValue::Template(ta), AttrValue::Template(tb)) => ta == tb,
        (AttrValue::Bool(ba), AttrValue::Bool(bb)) => ba == bb,
        (AttrValue::Border(ta, sa, ca), AttrValue::Border(tb, sb, cb)) => {
            attr_values_equal(ta, tb) && attr_values_equal(sa, sb) && attr_values_equal(ca, cb)
        }
        (AttrValue::Values(va), AttrValue::Values(vb)) => {
            va.len() == vb.len() && va.iter().zip(vb.iter()).all(|(x, y)| attr_values_equal(x, y))
        }
        _ => false,
    }
}

/// 比较两棵组件树的差异
pub fn diff_components(old: &[Component], new: &[Component]) -> Vec<DiffResult> {
    let max_len = old.len().max(new.len());
    let mut results = Vec::with_capacity(max_len);

    for i in 0..max_len {
        match (old.get(i), new.get(i)) {
            (Some(old_comp), Some(new_comp)) => {
                results.push(diff_component(old_comp, new_comp));
            }
            (None, Some(_)) => {
                results.push(DiffResult {
                    change: ComponentChange::Added,
                    children: Vec::new(),
                });
            }
            (Some(_), None) => {
                results.push(DiffResult {
                    change: ComponentChange::Removed,
                    children: Vec::new(),
                });
            }
            (None, None) => unreachable!(),
        }
    }

    results
}

/// 比较两个组件的差异
pub fn diff_component(old: &Component, new: &Component) -> DiffResult {
    if old.tag != new.tag {
        return DiffResult {
            change: ComponentChange::Replaced {
                old_tag: old.tag.clone(),
                new_tag: new.tag.clone(),
            },
            children: Vec::new(),
        };
    }

    let attrs_changed = !attrs_equal(&old.attributes, &new.attributes)
        || !attrs_equal(&old.hover_attributes, &new.hover_attributes)
        || !attrs_equal(&old.clicked_attributes, &new.clicked_attributes)
        || !attrs_equal(&old.pressed_attributes, &new.pressed_attributes)
        || !attrs_equal(&old.active_attributes, &new.active_attributes);

    let children_diff = diff_components(&old.children, &new.children);
    let children_changed = children_diff.iter().any(|d| d.has_changes());

    let change = if attrs_changed && children_changed {
        ComponentChange::ChildrenChanged
    } else if attrs_changed {
        let old_attrs = old.attributes.clone();
        let new_attrs = new.attributes.clone();
        ComponentChange::AttributesChanged { old_attrs, new_attrs }
    } else if children_changed {
        ComponentChange::ChildrenChanged
    } else {
        ComponentChange::Unchanged
    };

    DiffResult {
        change,
        children: children_diff,
    }
}

// ======================== 3. 增量更新 ========================

/// 增量更新结果
#[derive(Debug)]
pub struct IncrementalUpdate {
    /// 需要重建的组件 ID 列表（按深度优先顺序）
    pub rebuild_ids: Vec<u64>,
    /// 可以保留的组件 ID 列表
    pub preserved_ids: Vec<u64>,
    /// 是否需要全量重建（当结构变化太大时）
    pub full_rebuild: bool,
}

/// 计算增量更新计划
///
/// 遍历新旧组件树和 diff 结果，确定哪些组件需要重建、哪些可以保留。
/// 当变化比例超过阈值时，返回全量重建建议。
pub fn compute_incremental_update(
    old_components: &[Component],
    new_components: &[Component],
    diff_results: &[DiffResult],
) -> IncrementalUpdate {
    let mut rebuild_ids = Vec::new();
    let mut preserved_ids = Vec::new();

    collect_update_ids(old_components, new_components, diff_results, &mut rebuild_ids, &mut preserved_ids);

    let total = rebuild_ids.len() + preserved_ids.len();
    if total == 0 {
        return IncrementalUpdate {
            rebuild_ids,
            preserved_ids,
            full_rebuild: false,
        };
    }

    // 如果变化比例超过 60%，建议全量重建（增量更新开销可能更大）
    let change_ratio = rebuild_ids.len() as f32 / total as f32;
    let full_rebuild = change_ratio > 0.6;

    IncrementalUpdate {
        rebuild_ids,
        preserved_ids,
        full_rebuild,
    }
}

/// 递归收集需要重建和可以保留的组件 ID
fn collect_update_ids(
    old_components: &[Component],
    new_components: &[Component],
    diff_results: &[DiffResult],
    rebuild_ids: &mut Vec<u64>,
    preserved_ids: &mut Vec<u64>,
) {
    for (i, diff) in diff_results.iter().enumerate() {
        match &diff.change {
            ComponentChange::Unchanged => {
                // 组件本身未变化，检查子组件
                if let Some(new_comp) = new_components.get(i) {
                    preserved_ids.push(new_comp.id);
                }
                if !diff.children.is_empty() {
                    let old_children = old_components.get(i).map(|c| c.children.as_slice()).unwrap_or(&[]);
                    let new_children = new_components.get(i).map(|c| c.children.as_slice()).unwrap_or(&[]);
                    collect_update_ids(old_children, new_children, &diff.children, rebuild_ids, preserved_ids);
                }
            }
            ComponentChange::AttributesChanged { .. } => {
                // 属性变化，需要重建此组件
                if let Some(new_comp) = new_components.get(i) {
                    rebuild_ids.push(new_comp.id);
                }
            }
            ComponentChange::ChildrenChanged => {
                // 子树内存在变化。容器自身是否需重建取决于其属性有无变化：
                // 属性变了→重建容器；仅后代变了→保留容器实例（子节点增删由递归处理）。
                // 关键：不再无差别 collect_all_ids 整棵子树——那会把未变化的子组件也
                // 计入重建，使深层树单个叶子改动被误判为 100% 变更、误触发 full_rebuild。
                // 改为递归下钻 children diff，精确区分每个后代的重建/保留。
                let self_attrs_changed = match (old_components.get(i), new_components.get(i)) {
                    (Some(o), Some(n)) => {
                        !attrs_equal(&o.attributes, &n.attributes)
                            || !attrs_equal(&o.hover_attributes, &n.hover_attributes)
                            || !attrs_equal(&o.clicked_attributes, &n.clicked_attributes)
                            || !attrs_equal(&o.pressed_attributes, &n.pressed_attributes)
                            || !attrs_equal(&o.active_attributes, &n.active_attributes)
                    }
                    _ => true,
                };
                if let Some(new_comp) = new_components.get(i) {
                    if self_attrs_changed {
                        rebuild_ids.push(new_comp.id);
                    } else {
                        preserved_ids.push(new_comp.id);
                    }
                }
                let old_children = old_components.get(i).map(|c| c.children.as_slice()).unwrap_or(&[]);
                let new_children = new_components.get(i).map(|c| c.children.as_slice()).unwrap_or(&[]);
                collect_update_ids(old_children, new_children, &diff.children, rebuild_ids, preserved_ids);
            }
            ComponentChange::Replaced { .. } => {
                // 标签替换，需要重建
                if let Some(new_comp) = new_components.get(i) {
                    rebuild_ids.push(new_comp.id);
                    collect_all_ids(&new_comp.children, rebuild_ids);
                }
            }
            ComponentChange::Added => {
                if let Some(new_comp) = new_components.get(i) {
                    rebuild_ids.push(new_comp.id);
                    collect_all_ids(&new_comp.children, rebuild_ids);
                }
            }
            ComponentChange::Removed => {
                // 旧组件被删除，不需要保留
            }
        }
    }
}

/// 递归收集所有组件 ID
fn collect_all_ids(components: &[Component], ids: &mut Vec<u64>) {
    for comp in components {
        ids.push(comp.id);
        collect_all_ids(&comp.children, ids);
    }
}

// ======================== 4. 测试 ========================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cache_hit() {
        let content = r#"Window { title: "Test" width: 800px height: 600px }"#;
        let (c1, was_cached1) = parse_layout_cached("test", content);
        assert!(!was_cached1);

        let (c2, was_cached2) = parse_layout_cached("test", content);
        assert!(was_cached2);
        assert_eq!(c1.len(), c2.len());
    }

    #[test]
    fn test_parse_cache_invalidation() {
        let content = r#"Window { title: "Test" }"#;
        parse_layout_cached("test_inv", content);

        invalidate_cache("test_inv");

        let (_, was_cached) = parse_layout_cached("test_inv", content);
        assert!(!was_cached);
    }

    #[test]
    fn test_diff_unchanged() {
        let old = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { title: "Test" }"#
        );
        let new = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { title: "Test" }"#
        );
        let diff = diff_components(&old, &new);
        assert!(!diff.iter().any(|d| d.has_changes()));
    }

    #[test]
    fn test_diff_attribute_changed() {
        let old = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { title: "Old" }"#
        );
        let new = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { title: "New" }"#
        );
        let diff = diff_components(&old, &new);
        assert!(diff.iter().any(|d| d.has_changes()));
    }

    #[test]
    fn test_incremental_update_threshold() {
        // 构造一个大部分未变化的场景
        let old = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { VLayout { Button { text: "A" } Button { text: "B" } Button { text: "C" } } }"#
        );
        let new = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { VLayout { Button { text: "A" } Button { text: "B Changed" } Button { text: "C" } } }"#
        );
        let diff = diff_components(&old, &new);
        let update = compute_incremental_update(&old, &new, &diff);
        assert!(!update.full_rebuild);
        assert!(!update.rebuild_ids.is_empty());
    }

    /// 深度优先找第一个指定 tag 的节点（`Window` 根会把业务容器压在下层）。
    fn find_tag<'a>(nodes: &'a [Component], tag: &str) -> Option<&'a Component> {
        nodes.iter().find(|n| n.tag == tag).or_else(|| {
            nodes.iter().find_map(|n| find_tag(&n.children, tag))
        })
    }

    /// 深度优先收集所有指定 tag 的节点。
    fn collect_tag<'a>(nodes: &'a [Component], tag: &str, out: &mut Vec<&'a Component>) {
        for n in nodes {
            if n.tag == tag {
                out.push(n);
            }
            collect_tag(&n.children, tag, out);
        }
    }

    /// 回归护栏：Form 级 `label-width` 必须在**解析缓存这一层**就下沉到 `FormItem`，
    /// 因为平台建窗 / 原地导航 / 热重载 / 常驻层都是「从这里拿树、各自 locate」——
    /// 只在 `register_view` 两个入口补 pass 会让真正存活的那份视图拿到未下沉的树，
    /// 表现为 Form 子项标签宽度悄悄回落 locate 的默认 80（现场：桌面腿  第三轮）。
    #[test]
    fn form_label_width_propagates_before_any_locate() {
        let content = r#"Window { width: 800px; height: 600px;
            Form { label-width: 160px; label-position: right;
                FormItem { label: "名称" Input { name: "a" } }
                FormItem { label: "备注" label-width: 40px Input { name: "b" } }
            }
        }"#;
        let (components, _) = parse_layout_cached("ui/__test_form_propagate", content);

        // ① 树上的下沉：无显式声明的子项继承 Form 值；已显式声明的不得被覆盖
        let form = find_tag(&components, "Form").expect("Window 内的 Form 应存在");
        let mut items: Vec<&Component> = Vec::new();
        collect_tag(&form.children, "FormItem", &mut items);
        assert_eq!(items.len(), 2, "两个 FormItem 都应保留");
        let lw = |c: &Component| c.attributes.get("label-width").cloned();
        assert!(lw(items[0]).is_some(), "Form 级 label-width 应下沉到未声明的子项");
        assert!(matches!(lw(items[1]), Some(AttrValue::Number(v, _)) if (v - 40.0).abs() < 1e-6),
            "子项显式声明的 label-width 必须优先（or_insert 不得改写既有值）");
        // `label-position` 同样下沉
        assert!(items[0].attributes.contains_key("label-position"));

        // ② locate 的几何真的读到下沉值（这一步证明 pass 早于 locate 才有意义）
        let results = huiyu_gui_ui::tree::locate::locate(&components);
        let mut flat: Vec<&huiyu_gui_ui::tree::locate::LayoutResult> = Vec::new();
        fn flatten<'a>(
            rs: &'a [huiyu_gui_ui::tree::locate::LayoutResult],
            out: &mut Vec<&'a huiyu_gui_ui::tree::locate::LayoutResult>,
        ) {
            for r in rs {
                out.push(r);
                flatten(&r.children, out);
            }
        }
        flatten(&results, &mut flat);
        let items: Vec<&huiyu_gui_ui::tree::locate::LayoutResult> =
            flat.iter().copied().filter(|r| r.name == "FormItem").collect();
        assert_eq!(items.len(), 2, "两个 FormItem 都应被定位");
        let offset = |it: &huiyu_gui_ui::tree::locate::LayoutResult| {
            it.children.first().expect("FormItem 内应定位出字段组件").x - it.x
        };
        assert_eq!(offset(items[0]), 160.0,
            "继承 Form 的字段应右移下沉的 160px（改造前此处读到默认 80）");
        assert_eq!(offset(items[1]), 40.0,
            "子项显式 label-width 应优先于 Form 下沉值");
    }

    /// 同一 `.ui` 第二次装载（缓存命中分支）也必须带着下沉结果——原地导航/热重载走的正是命中路径。
    #[test]
    fn form_label_width_propagation_survives_cache_hit() {
        let content = r#"Window { Form { label-width: 120px; FormItem { label: "A" Input {} } } }"#;
        let (_, miss) = parse_layout_cached("ui/__test_form_propagate_hit", content);
        assert!(!miss, "首次装载应为未命中");
        let (components, hit) = parse_layout_cached("ui/__test_form_propagate_hit", content);
        assert!(hit, "第二次装载应命中缓存");
        let form = find_tag(&components, "Form").expect("Form 应存在");
        assert!(form.children.iter().any(|i| i.tag == "FormItem" && i.attributes.contains_key("label-width")),
            "缓存命中的树同样应已下沉（命中分支拿到的是已下沉的缓存树）");
    }

    /// 容器私有 `Style` 在缓存命中分支同样生效，且不泄漏到其他视图。
    #[test]
    fn private_style_survives_parse_cache_hit_without_leaking() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        crate::ui::style_sheet::clear_all();
        clear_cache();
        let content = r##"VLayout { Style { selector: "Button" background-color: "#777777" } Button {} }"##;
        let (first, miss) = parse_layout_cached("ui/__test_private_style_hit", content);
        assert!(!miss);
        let bg = |nodes: &[Component]| {
            find_tag(nodes, "Button")
                .and_then(|b| b.attributes.get("background-color"))
                .map(huiyu_gui_ui::tree::style::attr_value_repr)
        };
        assert_eq!(bg(&first).as_deref(), Some("#777777"));

        let (cached, hit) = parse_layout_cached("ui/__test_private_style_hit", content);
        assert!(hit);
        assert_eq!(bg(&cached).as_deref(), Some("#777777"), "缓存命中应重放私有规则");

        let (other, _) = parse_layout_cached("ui/__test_private_style_other", r#"VLayout { Button {} }"#);
        assert_eq!(bg(&other), None, "私有规则不得泄漏到其他视图");
        crate::ui::style_sheet::clear_all();
        clear_cache();
    }
}
