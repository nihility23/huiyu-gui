//! 设计器真实诊断聚合（0.1.8 · 阶段 2）。
//!
//! 以框架 [`core::ui::diagnostics`] 的结构化诊断为底座，叠加设计器工程层的
//! 资源清单与 i18n 检查，替换问题面板的 5 条种子文本，并为「运行前校验门禁」提供判定。

use std::path::{Path, PathBuf};

pub use huiyu_gui::core::ui::diagnostics::{Diagnostic, DiagnosticSeverity, Diagnostics, diagnose_ui_file};
use huiyu_gui::huiyu_gui_ui::tree::ast::{Item, UiDocument};

/// 递归收集工程内全部 `.ui` 文件（跳过 target/node_modules/.git）。
pub fn collect_ui_files(root: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Some(name) = p.file_name().and_then(|n| n.to_str())
                && matches!(name, "target" | "node_modules" | ".git") {
                    continue;
                }
            collect_ui_files(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("ui") {
            out.push(p);
        }
    }
    out.sort();
}

/// 对单个 `.ui` 文件执行全量诊断（框架层 + 资源清单）。
pub fn diagnose_file(path: &Path, project_root: &Path) -> Diagnostics {
    let mut out = diagnose_ui_file(path);
    if out.has_errors() {
        return out;
    }
    let Ok(src) = std::fs::read_to_string(path) else { return out };
    let file = path.to_string_lossy().to_string();
    let doc = UiDocument::parse(&src);
    for root in &doc.roots {
        check_asset_refs(root, &src, project_root, &file, &mut out);
    }
    out
}

/// 对整个工程执行诊断：所有 `.ui` + 资源清单 + i18n 词条表检查。
pub fn diagnose_project(project_root: &Path) -> Diagnostics {
    let mut out = Diagnostics::new();
    let mut files = Vec::new();
    collect_ui_files(project_root, &mut files);
    for f in &files {
        out.extend(diagnose_file(f, project_root).items);
    }
    // i18n：若存在 i18n 抽取结果但缺少 locales/_source.toml，给出非阻断提醒。
    let extracted = crate::i18n_extract::extract_from_root(project_root);
    let source_toml = project_root.join("locales").join("_source.toml");
    if !extracted.is_empty() && !source_toml.exists() {
        let d = Diagnostic::new(
            1,
            1,
            DiagnosticSeverity::Warning,
            "HYDES002",
            format!("发现 {} 条可提取文案，但缺少 locales/_source.toml", extracted.len()),
        )
        .with_file(project_root.to_string_lossy().to_string())
        .with_hint("执行 i18n 提取以生成词条表");
        out.push(d);
    }
    out
}

fn check_asset_refs(
    node: &huiyu_gui::huiyu_gui_ui::tree::ast::UiNode,
    src: &str,
    project_root: &Path,
    file: &str,
    out: &mut Diagnostics,
) {
    for item in &node.items {
        match item {
            Item::Attr(a) if a.name() == "src" => {
                let raw = a.value_text();
                let raw = raw.trim().trim_matches(|c| c == '"' || c == '\'');
                if raw.is_empty()
                    || raw.contains("{{")
                    || raw.starts_with("http")
                    || raw.starts_with("url(")
                    || raw.starts_with("data:")
                    || raw.starts_with(':')
                {
                    continue;
                }
                let candidates = [
                    project_root.join("assets").join(raw),
                    project_root.join(raw),
                ];
                if !candidates.iter().any(|p| p.exists()) {
                    let (line, column) = a.key.line_col(src);
                    out.push(
                        Diagnostic::new(
                            line,
                            column,
                            DiagnosticSeverity::Warning,
                            "HYDES001",
                            format!("资源清单未命中：src = \"{}\"", raw),
                        )
                        .with_file(file)
                        .with_hint("检查文件是否存在于 assets/ 或登记资源清单"),
                    );
                }
            }
            Item::Child(c) => check_asset_refs(c, src, project_root, file, out),
            _ => {}
        }
    }
}

/// 格式化为问题面板文本（每行一条，按错误优先排序）。
pub fn format_issues(diags: &Diagnostics) -> String {
    if diags.is_empty() {
        return "✓ 校验通过：0 错误 · 0 警告".to_string();
    }
    let mut sorted = diags.items.clone();
    sorted.sort_by_key(|d| (d.is_error(), d.line, d.column));
    let lines: Vec<String> = sorted
        .iter()
        .map(|d| {
            let tag = if d.is_error() { "✗ 错误" } else { "⚠ 警告" };
            let loc = d.file.as_deref().unwrap_or("<dsl>");
            let mut s = format!("{} {}:{}:{}  [{}] {}",
                tag, loc, d.line, d.column, d.code, d.message);
            if let Some(hint) = &d.hint {
                s.push_str(&format!("  — {}", hint));
            }
            s
        })
        .collect();
    format!(
        "校验汇总：{} 错误 · {} 警告\n{}",
        diags.errors().count(),
        diags.warnings().count(),
        lines.join("\n")
    )
}

/// 运行门禁：存在阻断错误时返回 `false`。
pub fn can_run(diags: &Diagnostics) -> bool {
    !diags.has_errors()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnose_file_reports_real_syntax_error() {
        let dir = std::env::temp_dir().join("huiyu-diag-test");
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("broken.ui");
        std::fs::write(&f, "Window {\n  Button {\n    v-algin: center\n  }\n}\n").unwrap();
        let d = diagnose_file(&f, &dir);
        assert!(d.has_errors());
        assert!(d.items.iter().any(|x| x.code == "HYUI021"));
        let _ = std::fs::remove_file(&f);
    }

    #[test]
    fn format_issues_and_gate() {
        let mut d = Diagnostics::new();
        assert!(can_run(&d));
        assert!(format_issues(&d).contains("0 错误"));
        d.push(Diagnostic::new(3, 5, DiagnosticSeverity::Error, "HYUI001", "多余的 '}'"));
        assert!(!can_run(&d));
        let text = format_issues(&d);
        assert!(text.contains("1 错误") && text.contains("HYUI001") && text.contains(":3:5"));
    }
}
