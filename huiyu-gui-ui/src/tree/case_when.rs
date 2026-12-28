//! `Case` / `When` / `Else` 条件分支组件（构建期折叠到 `hidden`）。
//!
//! # 语法（组件形式）
//!
//! ```text
//! Case {
//!     When { condition: {{mode == 0}} Label { text: "模式 A" } }
//!     When { condition: {{mode == 1}} Label { text: "模式 B" } }
//!     Else { Label { text: "其它模式" } }
//! }
//! ```
//!
//! `Case` 是透明的条件容器：按声明顺序求各 `When` 的 `condition`，**第一条命中**的分支
//! 整棵子树显示，其余分支（含 `Else`）隐藏；所有 `When` 都不命中且有 `Else` 时显示 `Else`。
//! 没有 `Else` 且全不命中时全隐藏。一个分支可包含任意多个子节点（整棵子树）。
//!
//! # 实现口径
//!
//! 在 `super::tokenizer::parse_layout_unchecked` 构树后立刻做**语法脱糖**：
//! 摘掉 `Case` / `When` / `Else` 三个结构节点，把命中条件合成 `hidden: {{表达式}}`
//! 写回各分支的子节点，再把它们平铺回 `Case` 原本所在的位置。因此：
//! - `locate` / `build_widgets_recursive` 看到的已是普通组件树，`layout_results` 天然逐位对齐，
//!   无需在多个建窗入口做锁步结构改写；
//! - 显隐求值完全复用运行期既有 `hidden` 通道（布局绑定 → `eval_binding_expr` → 重排 →
//!   `is_hidden_component` 级联截断），不引入第二套求值器；
//! - `Repeater` 行模板里折叠出的 `hidden` 表达式按当前行字段求值，与外层写法一致。

use huiyu_gui_common::knob::TriKnob;

#[cfg(test)]
use std::collections::HashMap;

use super::tokenizer::{AttrValue, Component};

/// DSL **严格档**旋钮（`HYGUI_STRICT_DSL=1`）：把「只可能是写错」的条件分支形态
/// （`Else` 之后再出现 `When` / 重复 `Else`）从 `warn` 升级为构建期 `panic`。
/// 常驻单测可在同一进程里切换两档并复位，故用带进程内旁路的 `TriKnob`。
static STRICT_DSL_KNOB: TriKnob = TriKnob::new("HYGUI_STRICT_DSL");

/// 读取严格档（`HYGUI_STRICT_DSL` 或 `set_strict_dsl` 的进程内旁路）。
pub fn strict_dsl() -> bool {
    STRICT_DSL_KNOB.get()
}

/// 进程内切换严格档（单测与自检工具用；优先级高于环境变量）。
pub fn set_strict_dsl(on: bool) {
    STRICT_DSL_KNOB.set(on);
}

/// 把条件属性值归一成可嵌入 `hidden` 的**表达式原文**。
/// - 纯字段 `{{flag}}`（Interpolation）⇒ 字段名 `flag`；
/// - 表达式 `{{count>0}}`（Expression）⇒ 原文 `count>0`；
/// - 布尔字面 `true`/`false` 与数字字面 ⇒ 其文本；
/// - 其余不可识别形态 ⇒ `None`（折叠侧按 `false` 兜底并告警）。
fn condition_text(v: &AttrValue) -> Option<String> {
    match v {
        AttrValue::Interpolation(name) => Some(name.clone()),
        AttrValue::Expression(expr) => Some(expr.clone()),
        AttrValue::Bool(b) => Some(b.to_string()),
        AttrValue::Number(n, _) => Some(n.to_string()),
        _ => None,
    }
}

/// 某分支的 `hidden` 表达式 = 「前面任一分支已命中」或「本分支条件不成立」：
///
/// - `When`（带自身条件 `own`）⇒ `(C0) || … || !(own)`；
/// - `Else`（无自身条件）⇒ `(C0) || …`（全不命中才显示）。
///
/// 全由运行期求值判定，本函数不预判真假——正因如此才无需在建窗时拿到模型初值。
fn build_hidden(preceding: &[String], own: Option<&str>) -> String {
    let mut parts: Vec<String> = preceding.iter().map(|p| format!("({})", p)).collect();
    if let Some(o) = own {
        parts.push(format!("!({})", o));
    }
    if parts.is_empty() {
        "false".to_string()
    } else {
        parts.join(" || ")
    }
}

/// 组件的可读标识：`标签名(id: "...")`，未写 `id:`/`name:` 时退回标签名。
fn component_label(component: &Component) -> String {
    match component.attributes.get("id").or_else(|| component.attributes.get("name")) {
        Some(AttrValue::String(s)) if !s.is_empty() => format!("{}(id: \"{}\")", component.tag, s),
        _ => component.tag.clone(),
    }
}

/// 只可能是写错的折叠形态的统一诊断出口：默认 `warn` 且保守处理，`HYGUI_STRICT_DSL=1` 时 panic。
fn report_error(msg: String) {
    tracing::warn!("{msg}");
    assert!(!strict_dsl(), "[HYGUI_STRICT_DSL] {msg}");
}

/// 给任意组件叠加一条 `hidden` 条件；若组件自身已有 `hidden`，按「原条件 || 新条件」合并，
/// 不覆盖用户自己的显隐约束。
///
/// 既有 `hidden` 的形态须与 `locate::attr_bool` / `layout_bindings` 的求值口径对齐：
/// - `Bool(true)`、`"true"` / `"1"`、非零数字 ⇒ 已恒隐，无需再叠；
/// - `Expression(e)` / `Interpolation(f)` ⇒ 合成为 `Expression("(e) || (hidden_src)")`
///   （纯字段绑定 `hidden: {{flag}}` 解析为 `Interpolation`，旧实现落入 `_` 臂将其静默覆盖）；
/// - `Template(t)`（反引号混排模板）⇒ 合成为 `Template("(t) || (hidden_src)")`，
///   保留 `{{}}` 交 `layout_bindings` 的模板求值；
/// - 其余可见形态（`Bool(false)`、`"false"` / `"0"`、零数字等）⇒ 直接取新条件。
///
/// 本函数是「叠加 hidden」的唯一口径，`case_when::apply_hidden` 与 core 侧
/// `WidgetFactory::combine_hidden_text`（Repeater 锚点显隐继承）共用，避免两处分叉。
pub fn combine_hidden_attr(child: &mut Component, hidden_src: &str) {
    let merged = match child.attributes.get("hidden") {
        None => Some(AttrValue::Expression(hidden_src.to_string())),
        Some(AttrValue::Bool(true)) => return,
        Some(AttrValue::Bool(false)) => Some(AttrValue::Expression(hidden_src.to_string())),
        Some(AttrValue::String(s)) if matches!(s.as_str(), "true" | "1") => return,
        Some(AttrValue::Number(n, _)) if *n != 0.0 => return,
        Some(AttrValue::Expression(existing)) => {
            Some(AttrValue::Expression(format!("({existing}) || ({hidden_src})")))
        }
        Some(AttrValue::Interpolation(field)) => {
            Some(AttrValue::Expression(format!("({field}) || ({hidden_src})")))
        }
        Some(AttrValue::Template(t)) if t.contains("{{") => {
            Some(AttrValue::Template(format!("({t}) || ({hidden_src})")))
        }
        Some(_) => Some(AttrValue::Expression(hidden_src.to_string())),
    };
    if let Some(value) = merged {
        child.attributes.insert("hidden".to_string(), value);
    }
}

/// 给分支子节点叠加 `hidden` 条件；若子节点自身已有 `hidden`，按「原条件 || 分支条件」合并，
/// 不覆盖用户自己的显隐约束。
fn apply_hidden(child: &mut Component, hidden_src: &str) {
    combine_hidden_attr(child, hidden_src);
}

/// 强制整支永隐（用于 `Else` 之后的非法分支 / 重复 `Else`）。
fn force_hidden(child: &mut Component) {
    child.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
}

/// 展开一个 `Case` 节点，返回应平铺回父 children 的分支内容节点（已按条件叠好 `hidden`）。
fn expand_case(case: &Component) -> Vec<Component> {
    let label = component_label(case);
    if !case.attributes.is_empty() {
        tracing::warn!("Case 容器（{label}）不消费属性，已忽略：{:?}", case.attributes.keys().collect::<Vec<_>>());
    }
    let mut out = Vec::new();
    let mut preceding: Vec<String> = Vec::new();
    let mut else_seen = false;

    for branch in &case.children {
        match branch.tag.as_str() {
            "When" => {
                let own = match branch.attributes.get("condition") {
                    Some(v) => condition_text(v).unwrap_or_else(|| {
                        tracing::warn!(
                            "When 的 condition 取值无法识别为表达式（{}）：视为恒不成立",
                            component_label(branch)
                        );
                        "false".to_string()
                    }),
                    None => {
                        tracing::warn!("When 缺少 condition（{}）：视为恒不成立", component_label(branch));
                        "false".to_string()
                    }
                };
                if branch.attributes.len() > 1 {
                    tracing::warn!(
                        "When 只消费 condition（{}），其余属性已忽略：{:?}",
                        component_label(branch),
                        branch.attributes.keys().filter(|k| *k != "condition").collect::<Vec<_>>()
                    );
                }
                let hidden = if else_seen {
                    report_error(format!(
                        "Case 分支 `When` ({}) 位于 `Else` 之后：永不显示，请检查分支顺序（`Else` 必须是最后一条）",
                        component_label(branch)
                    ));
                    None
                } else {
                    let h = build_hidden(&preceding, Some(&own));
                    preceding.push(own);
                    Some(h)
                };
                for child in &branch.children {
                    let mut c = child.clone();
                    match &hidden {
                        Some(h) => apply_hidden(&mut c, h),
                        None => force_hidden(&mut c),
                    }
                    out.push(c);
                }
            }
            "Else" => {
                if !branch.attributes.is_empty() {
                    tracing::warn!("Else 不消费属性（{}），已忽略：{:?}", component_label(branch), branch.attributes.keys().collect::<Vec<_>>());
                }
                let hidden = if else_seen {
                    report_error(format!(
                        "Case 出现重复 `Else`（{}）：仅第一条 `Else` 生效，其后这条永不显示",
                        component_label(branch)
                    ));
                    None
                } else {
                    else_seen = true;
                    Some(build_hidden(&preceding, None))
                };
                for child in &branch.children {
                    let mut c = child.clone();
                    match &hidden {
                        Some(h) => apply_hidden(&mut c, h),
                        None => force_hidden(&mut c),
                    }
                    out.push(c);
                }
            }
            other => {
                report_error(format!(
                    "Case 容器（{label}）内只接受 `When` / `Else` 分支，发现 `{}`（{}）：按无条件内容透传",
                    other,
                    component_label(branch)
                ));
                out.extend(branch.children.iter().cloned());
            }
        }
    }
    out
}

/// 构建期折叠 `Case` / `When` / `Else` 结构节点（幂等：折叠后树中不再含这三个标签）。
///
/// 自顶向下递归：遇到 `Case` 时先递归折叠其分支子树（处理嵌套 `Case`），再按条件叠
/// `hidden` 并把分支内容平铺回原位；游离的 `When` / `Else` 告警后透明透传，不静默丢内容。
pub fn fold_case_when(components: &mut Vec<Component>) {
    let mut next = Vec::with_capacity(components.len());
    for mut comp in components.drain(..) {
        match comp.tag.as_str() {
            "Case" => {
                // 只递归各分支内部（处理嵌套 Case），不能把分支列表本身当普通 children 折叠，
                // 否则 `When`/`Else` 会被当成游离标签先拆掉。
                for branch in &mut comp.children {
                    fold_case_when(&mut branch.children);
                }
                next.extend(expand_case(&comp));
            }
            "When" | "Else" => {
                report_error(format!(
                    "`{}`（{}）必须写在 `Case` 容器内：按无条件内容透传",
                    comp.tag,
                    component_label(&comp)
                ));
                fold_case_when(&mut comp.children);
                next.extend(comp.children);
            }
            _ => {
                fold_case_when(&mut comp.children);
                next.push(comp);
            }
        }
    }
    *components = next;
}

/// 诊断 / 单测用：按运行期口径判断组件最终是否隐藏。
/// `Expression` 走 `interp::eval`，求值失败 ⇒ 视为不隐藏（与 `apply_layout_bindings`
/// 「失败保持原值、未解析表达式被 `is_hidden_component` 判为可见」一致）。
#[cfg(test)]
fn is_hidden(c: &Component, fields: &HashMap<String, String>) -> bool {
    match c.attributes.get("hidden") {
        Some(AttrValue::Bool(b)) => *b,
        Some(AttrValue::Expression(e)) => match super::interp::ast_of(e) {
            Ok(ast) => {
                let get = |n: &str| -> Option<String> { fields.get(n).cloned() };
                match super::interp::eval(&ast, &get) {
                    Ok(v) => v.to_string() == "true",
                    Err(_) => false,
                }
            }
            Err(_) => false,
        },
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tokenizer::parse_layout;

    fn fmap(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    fn hidden_expr(c: &Component) -> Option<String> {
        match c.attributes.get("hidden") {
            Some(AttrValue::Expression(e)) => Some(e.clone()),
            _ => None,
        }
    }

    #[test]
    fn three_branch_case_folds_to_expected_hidden_expressions() {
        let dsl = r#"VLayout {
                Case {
                    When { condition: {{mode == 0}} Label { text: "A" } }
                    When { condition: {{mode == 1}} Label { text: "B" } }
                    Else { Label { text: "C" } }
                }
            }"#;
        let mut comps = parse_layout(dsl);
        let children = &mut comps[0].children;
        assert_eq!(children.len(), 3, "Case/When/Else 结构节点应被平铺");
        assert!(children.iter().all(|c| c.tag == "Label"));
        assert_eq!(hidden_expr(&children[0]).as_deref(), Some("!(mode == 0)"));
        assert_eq!(hidden_expr(&children[1]).as_deref(), Some("(mode == 0) || !(mode == 1)"));
        assert_eq!(hidden_expr(&children[2]).as_deref(), Some("(mode == 0) || (mode == 1)"));
    }

    #[test]
    fn runtime_semantics_exactly_one_branch_visible() {
        let comps = parse_layout(
            r#"Case {
                When { condition: {{mode == 0}} Label { text: "A" } }
                When { condition: {{mode == 1}} Label { text: "B" } }
                Else { Label { text: "C" } }
            }"#,
        );
        let f = fmap(&[("mode", "0")]);
        assert_eq!(comps.iter().filter(|c| !is_hidden(c, &f)).map(|c| c.attributes.get("text")).collect::<Vec<_>>(),
            vec![Some(&AttrValue::String("A".into()))]);
        let f = fmap(&[("mode", "1")]);
        assert_eq!(comps.iter().filter(|c| !is_hidden(c, &f)).map(|c| c.attributes.get("text")).collect::<Vec<_>>(),
            vec![Some(&AttrValue::String("B".into()))]);
        let f = fmap(&[("mode", "2")]);
        assert_eq!(comps.iter().filter(|c| !is_hidden(c, &f)).map(|c| c.attributes.get("text")).collect::<Vec<_>>(),
            vec![Some(&AttrValue::String("C".into()))]);
    }

    #[test]
    fn no_else_all_hidden_when_nothing_matches() {
        let comps = parse_layout(
            r#"Case {
                When { condition: {{score > 90}} Label { text: "优秀" } }
                When { condition: {{score > 60}} Label { text: "及格" } }
            }"#,
        );
        assert_eq!(hidden_expr(&comps[0]).as_deref(), Some("!(score > 90)"));
        assert_eq!(hidden_expr(&comps[1]).as_deref(), Some("(score > 90) || !(score > 60)"));
        let f = fmap(&[("score", "50")]);
        assert!(comps.iter().all(|c| is_hidden(c, &f)));
        let f = fmap(&[("score", "70")]);
        assert!(!is_hidden(&comps[1], &f) && is_hidden(&comps[0], &f));
    }

    #[test]
    fn branch_may_contain_multiple_nodes_and_subtrees() {
        let comps = parse_layout(
            r#"VLayout {
                Case {
                    When { condition: {{nested}}
                        VLayout { Label { text: "详情 1" } Label { text: "详情 2" } }
                    }
                    Else { Label { text: "收起" } }
                }
            }"#,
        );
        let children = &comps[0].children;
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].tag, "VLayout");
        assert_eq!(children[0].children.len(), 2, "分支内整棵子树应原样保留");
        assert_eq!(hidden_expr(&children[0]).as_deref(), Some("!(nested)"));
        assert_eq!(hidden_expr(&children[1]).as_deref(), Some("(nested)"));
    }

    #[test]
    fn short_circuit_and_eval_failure_fall_back_to_visible() {
        let comps = parse_layout(
            r#"Case {
                When { condition: {{show && (100 / denom >= 0)}} Label { text: "命中" } }
                Else { Label { text: "未命中" } }
            }"#,
        );
        assert_eq!(hidden_expr(&comps[0]).as_deref(), Some("!(show && (100 / denom >= 0))"));
        let f = fmap(&[("show", "false"), ("denom", "0")]);
        assert!(is_hidden(&comps[0], &f), "短路为假应走 Else");
        assert!(!is_hidden(&comps[1], &f));
        let f = fmap(&[("show", "true"), ("denom", "0")]);
        assert!(!is_hidden(&comps[0], &f), "除法失败保持原值 ⇒ 可见");
    }

    #[test]
    fn external_hidden_is_combined_not_overwritten() {
        let comps = parse_layout(
            r#"Case {
                When { condition: {{a}} Label { hidden: true text: "A" } }
            }"#,
        );
        assert!(matches!(comps[0].attributes.get("hidden"), Some(AttrValue::Bool(true))));
    }

    #[test]
    fn nested_case_and_row_scope_fold() {
        let comps = parse_layout(
            r#"Repeater {
                model: {{rows}}
                HLayout {
                    Case {
                        When { condition: {{done}} Label { text: "已完成" } }
                        Else { Label { text: "未完成" } }
                    }
                }
            }"#,
        );
        let row = &comps[0].children[0].children;
        assert_eq!(row.len(), 2);
        assert_eq!(hidden_expr(&row[0]).as_deref(), Some("!(done)"));
        assert_eq!(hidden_expr(&row[1]).as_deref(), Some("(done)"));
    }

    #[test]
    fn fold_is_idempotent() {
        let mut comps = parse_layout(r#"Case { When { condition: {{a}} Label { text: "A" } } }"#);
        fold_case_when(&mut comps);
        assert_eq!(comps.len(), 1);
        assert_eq!(hidden_expr(&comps[0]).as_deref(), Some("!(a)"));
    }

    #[test]
    fn illegal_else_after_else_forces_hidden_without_panic_in_default_mode() {
        set_strict_dsl(false);
        let comps = parse_layout(
            r#"Case {
                When { condition: {{a}} Label { text: "A" } }
                Else { Label { text: "B" } }
                When { condition: {{b}} Label { text: "C" } }
                Else { Label { text: "D" } }
            }"#,
        );
        assert_eq!(comps.len(), 4);
        assert!(matches!(comps[2].attributes.get("hidden"), Some(AttrValue::Bool(true))));
        assert!(matches!(comps[3].attributes.get("hidden"), Some(AttrValue::Bool(true))));
    }

    #[test]
    fn strict_dsl_knob_escalates_illegal_branch_to_panic() {
        set_strict_dsl(false);
        let dsl = r#"Case { Else { Label { text: "A" } } When { condition: {{b}} Label { text: "B" } } }"#;
        fold_case_when(&mut parse_layout(dsl));
        set_strict_dsl(true);
        let panicked = std::panic::catch_unwind(|| fold_case_when(&mut parse_layout(dsl))).is_err();
        set_strict_dsl(false);
        assert!(panicked, "HYGUI_STRICT_DSL 开档时 `Else` 之后的分支必须报错");
    }

    #[test]
    fn dangling_when_passes_content_through() {
        set_strict_dsl(false);
        let comps = parse_layout(r#"VLayout { When { condition: {{x}} Label { text: "A" } } }"#);
        assert_eq!(comps[0].children.len(), 1);
        assert_eq!(comps[0].children[0].tag, "Label");
        assert!(!comps[0].children[0].attributes.contains_key("hidden"));
    }

    /// 分支子节点自身的 `hidden: {{flag}}`（纯字段绑定，Interpolation）必须与原条件合并，
    /// 不能被折叠出的分支条件覆盖——与 `fold_stack_layouts` 的 `condition_text` 口径一致。
    #[test]
    fn external_interpolation_hidden_is_combined_not_overwritten() {
        let comps = parse_layout(
            r#"Case {
                When { condition: {{a}} Label { hidden: {{b}} text: "A" } }
            }"#,
        );
        assert_eq!(hidden_expr(&comps[0]).as_deref(), Some("(b) || (!(a))"));
        for (b, a) in [("true", "true"), ("false", "true"), ("true", "false"), ("false", "false")] {
            let f = fmap(&[("a", a), ("b", b)]);
            let expect_hidden = b == "true" || a == "false";
            assert_eq!(
                is_hidden(&comps[0], &f), expect_hidden,
                "a={a} b={b} 应隐藏={expect_hidden}"
            );
        }
    }

    /// `combine_hidden_attr` 对既有 `hidden` 各形态的合并口径须与 `locate::attr_bool` 对齐。
    #[test]
    fn combine_hidden_attr_covers_all_existing_forms() {
        let mut c = parse_layout(r#"Label { hidden: `{{b}}` }"#).remove(0);
        // 反引号模板
        combine_hidden_attr(&mut c, "!(a)");
        assert!(matches!(c.attributes.get("hidden"), Some(AttrValue::Template(t)) if t == "({{b}}) || (!(a))"));

        // 字面 true / "1" 恒隐，不得被覆盖
        for v in [AttrValue::Bool(true), AttrValue::String("true".into()), AttrValue::String("1".into()), AttrValue::Number(2.0, None)] {
            let mut c = Component::new("Label".to_string());
            c.attributes.insert("hidden".into(), v.clone());
            combine_hidden_attr(&mut c, "!(a)");
            assert_eq!(c.attributes.get("hidden"), Some(&v), "恒隐形态 {v:?} 应原样保留");
        }

        // 字面 false / "false" 视为可见，直接取分支条件
        for v in [AttrValue::Bool(false), AttrValue::String("false".into()), AttrValue::Number(0.0, None)] {
            let mut c = Component::new("Label".to_string());
            c.attributes.insert("hidden".into(), v);
            combine_hidden_attr(&mut c, "!(a)");
            assert_eq!(hidden_expr(&c).as_deref(), Some("!(a)"));
        }
    }
}
