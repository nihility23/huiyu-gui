//! 框架级 `.ui` 结构化诊断（0.1.8 · F1）。
//!
//! 在 [`huiyu_gui_ui::tree::diagnostics`] 的结构/CST 诊断之上叠加 **catalog 语义检查**
//! （tag / 属性名 / 封闭枚举 / 事件名 / `@include`），产出统一 [`Diagnostics`] 集合。
//! `#[view]` 宏、`hyui-ui-lint` 与设计器问题面板共用本口径，杜绝「三处三套校验」。
//!
//! # 误报控制
//!
//! - 结构层有错误时跳过语义层（避免破损 CST 上产生噪声）；
//! - 属性名完全未知但**不像拼写错误**时只给 Warning，不阻断运行；
//! - 仅与已知属性编辑距离 ≤ 2 的疑似拼写错误定为 Error 并给出修正建议。

use std::path::Path;

pub use huiyu_gui_ui::tree::diagnostics::{
    Diagnostic, DiagnosticSeverity, Diagnostics, diagnose_source, line_col,
};

use huiyu_gui_ui::tree::ast::{Attr, Item, UiDocument, UiNode};
use huiyu_gui_ui::tree::attr_enum::normalize_keyword;

use crate::catalog;

/// 跨所有组件通用的 DSL 属性（布局 / 标识 / 交互 / 样式 / 事件前缀）。
const COMMON_ATTRS: &[&str] = &[
    "name", "id", "visible", "enabled", "hidden",
    "x", "y", "width", "height", "min-width", "min-height", "max-width", "max-height",
    "weight", "space", "padding", "padding-left", "padding-right", "padding-top", "padding-bottom",
    "margin", "margin-left", "margin-right", "margin-top", "margin-bottom",
    "h-align", "v-align", "gravity", "direction", "orientation",
    "background", "background-color", "border-color", "border-width", "border-radius",
    "box-shadow", "opacity", "clip", "clip-children",
    "color", "font-family", "font-size", "font-weight", "line-height",
    "text-align", "vertical-align", "tooltip", "cursor",
    "gesture-enabled", "focusable", "draggable", "accept-drop",
    "on-click", "action", "style", "class",
];

/// 全局有效事件名（在所有 tag 上均可绑定的通用事件）。
const GLOBAL_EVENTS: &[&str] = &[
    "click", "doubleclick", "mousedown", "mouseup", "mousemove", "mouseenter", "mouseleave",
    "wheel", "mousedrag", "keydown", "keyup", "focus", "blur", "contextmenu",
    "input", "change", "confirm", "clear", "select", "scroll", "drop",
    "tap", "doubletap", "longpress", "pan", "swipe", "pinch", "rotate",
    "globalkeydown", "cursorchange", "breakpoint", "visible-change", "triggered", "close", "load",
];

/// 对一段 `.ui` 文本执行完整诊断（结构 + CST + catalog 语义），带文件路径。
pub fn diagnose_ui(src: &str, file: &str) -> Diagnostics {
    let mut out = diagnose_source(src).with_file(file);
    if out.has_errors() {
        return out;
    }
    let doc = UiDocument::parse(src);
    for root in &doc.roots {
        diagnose_node(root, src, &mut out);
    }
    out.with_file(file)
}

/// 从磁盘读取 `.ui` 文件执行完整诊断，并额外检查 `@include` 引用是否存在。
pub fn diagnose_ui_file(path: &Path) -> Diagnostics {
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            let mut out = Diagnostics::new();
            out.push(
                Diagnostic::new(1, 1, DiagnosticSeverity::Error, "HYUI000", format!("读取失败: {}", e))
                    .with_file(path.to_string_lossy().to_string()),
            );
            return out;
        }
    };
    let file = path.to_string_lossy().to_string();
    let mut out = diagnose_ui(&src, &file);
    if !out.has_errors()
        && let Some(base) = path.parent()
    {
        let mut deps = Vec::new();
        if let Err(e) =
            huiyu_gui_ui::tree::include::expand_includes_with_deps(&src, base, &mut deps)
        {
            out.push(
                Diagnostic::new(
                    1,
                    1,
                    DiagnosticSeverity::Error,
                    "HYUI024",
                    format!("@include 展开失败: {}", e),
                )
                .with_file(file)
                .with_hint("检查相对路径或文件名大小写"),
            );
        }
    }
    out
}

fn diagnose_node(node: &UiNode, src: &str, out: &mut Diagnostics) {
    let tag = node.tag_name();
    // 自定义组件、Action 等由应用/工厂动态登记，不视为未知 tag。
    let known = catalog::entry(tag).is_some()
        || catalog::is_reserved_tag(tag)
        || crate::ui::is_registered_custom(tag)
        || crate::ui::is_registered_custom_widget(tag);
    if !known {
        let (line, column) = node.tag.line_col(src);
        out.push(
            Diagnostic::new(
                line,
                column,
                DiagnosticSeverity::Error,
                "HYUI020",
                format!("未登记的组件标签 `{}`", tag),
            )
            .with_hint("检查拼写，或通过自定义组件注册"),
        );
    }

    let attrs: Vec<&str> = catalog::find_attrs(tag)
        .map(|list| list.to_vec())
        .unwrap_or_default();
    let tag_events = catalog::events(tag);

    for item in &node.items {
        match item {
            Item::Attr(a) => check_attr(a, tag, &attrs, tag_events, src, out),
            Item::Child(c) => diagnose_node(c, src, out),
            Item::Pseudo(p) => {
                for it in &p.items {
                    if let Item::Attr(a) = it {
                        check_attr(a, tag, &attrs, tag_events, src, out);
                    }
                }
            }
        }
    }
}

fn check_attr(
    attr: &Attr,
    tag: &str,
    attrs: &[&str],
    tag_events: &'static [&'static str],
    src: &str,
    out: &mut Diagnostics,
) {
    let key = attr.name();
        let (line, column) = attr.key.line_col(src);
        if key.starts_with('@') {
            let ev = &key[1..];
            if !tag_events.contains(&ev) && !GLOBAL_EVENTS.contains(&ev) {
                out.push(
                    Diagnostic::new(
                        line,
                        column,
                        DiagnosticSeverity::Warning,
                        "HYUI023",
                        format!("组件 `{}` 上未登记事件 `@{}`", tag, ev),
                    )
                    .with_hint(format!("本组件常用事件：{}", tag_events.join(" / "))),
                );
            }
            return;
        }
        if key.starts_with(':') || key == "selected" {
            return; // 伪类简写形态由 CST 处理
        }
        let in_tag = attrs.contains(&key);
        let in_common = COMMON_ATTRS.contains(&key);
        if !in_tag && !in_common {
            // 仅在编辑距离很近时判为拼写错误（阻断），否则为提示性警告。
            let candidates: Vec<&str> = attrs
                .iter()
                .copied()
                .chain(COMMON_ATTRS.iter().copied())
                .filter(|c| edit_distance(key, c) <= 2)
                .take(3)
                .collect();
            if !candidates.is_empty() {
                out.push(
                    Diagnostic::new(
                        line,
                        column,
                        DiagnosticSeverity::Error,
                        "HYUI021",
                        format!("属性 `{}` 拼写疑似错误（组件 `{}`）", key, tag),
                    )
                    .with_hint(format!("你可能想写：{}", candidates.join(" / "))),
                );
            } else {
                out.push(
                    Diagnostic::new(
                        line,
                        column,
                        DiagnosticSeverity::Warning,
                        "HYUI021",
                        format!("属性 `{}` 未在 catalog 登记（组件 `{}`）", key, tag),
                    ),
                );
            }
            return;
        }
        // 封闭枚举属性校验（仅词法层面明确的字符串值；跳过插值/变量/模板）。
        if let Some(allowed) = catalog::enum_values(key)
            && let Some(tok) = attr.value.first()
            && matches!(tok.kind, huiyu_gui_ui::tree::ast::TokKind::Word | huiyu_gui_ui::tree::ast::TokKind::Str)
        {
            let raw = if tok.kind == huiyu_gui_ui::tree::ast::TokKind::Str {
                tok.text.trim_matches(|c| c == '"' || c == '\'')
            } else {
                tok.text.as_str()
            };
            let norm = normalize_keyword(raw);
            if !allowed.iter().any(|v| normalize_keyword(v) == norm) {
                out.push(
                    Diagnostic::new(
                        line,
                        column,
                        DiagnosticSeverity::Error,
                        "HYUI022",
                        format!("属性 `{}` 的值 `{}` 不在封闭枚举内", key, raw),
                    )
                    .with_hint(format!("合法取值：{}", allowed.join(" | "))),
                );
            }
        }
}

/// 朴素 Levenshtein 编辑距离（属性名通常 < 32 字符，诊断路径非热路径）。
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_tag_and_attr_typo_are_reported() {
        let src = "Window {\n  Buttonn {\n    v-algin: center\n    text: \"ok\"\n  }\n}\n";
        let d = diagnose_ui(src, "demo.ui");
        assert!(d.items.iter().any(|x| x.code == "HYUI020" && x.line == 2));
        assert!(d.items.iter().any(|x| x.code == "HYUI021" && x.line == 3 && x.is_error()));
        assert!(d.items.iter().all(|x| x.file.as_deref() == Some("demo.ui")));
    }

    #[test]
    fn enum_violation_is_blocking_error() {
        let src = "Window {\n  Button {\n    h-align: midle\n  }\n}\n";
        let d = diagnose_ui(src, "demo.ui");
        assert!(d.items.iter().any(|x| x.code == "HYUI022" && x.line == 3));
    }

    #[test]
    fn valid_dsl_produces_no_diagnostics() {
        let src = "Window {\n  Button {\n    text: \"确定\"\n    h-align: center\n    @click: \"on_ok\"\n  }\n}\n";
        let d = diagnose_ui(src, "demo.ui");
        assert!(d.is_empty(), "{:?}", d.items);
    }

    #[test]
    fn unknown_event_is_warning_not_error() {
        let src = "Window {\n  Button {\n    @clik: \"on_ok\"\n  }\n}\n";
        let d = diagnose_ui(src, "demo.ui");
        assert!(d.items.iter().any(|x| x.code == "HYUI023" && !x.is_error()));
        assert!(!d.has_errors());
    }
}
