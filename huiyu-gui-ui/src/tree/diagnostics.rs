//! 结构化多诊断契约（0.1.8 · F1）。
//!
//! 与 [`super::tokenizer::validate_layout_structure`]「首错即返 `String`」不同，本模块提供
//! **一次收集全部问题**的结构化诊断：`file / line / column / severity / code / message / hint`，
//! 供 `#[view]` 编译期门禁、`hyui-ui-lint`、设计器问题面板共用同一口径。
//!
//! # 分层边界
//!
//! - 本模块位于 `huiyu-gui-ui`（底层、纯 Rust），只做**词法/结构/CST 层**检查；
//! - 组件 tag 与属性是否登记在 catalog、事件名是否合法等**语义层**检查由
//!   `huiyu-gui-core::ui::diagnostics` 在本契约之上叠加，避免底层反向依赖 core。
//! - 所有检查均为 additive：不改 `parse_layout` / `validate_layout_structure` 既有行为。

use logos::Logos;

use super::ast::{Item, Pseudo, UiDocument, UiNode};
use super::tokenizer::RawToken;

/// 诊断级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagnosticSeverity {
    /// 阻断错误（语法结构、非法字面量等）。
    Error,
    /// 警告（可疑写法，不阻断运行）。
    Warning,
    /// 提示。
    Info,
}

impl DiagnosticSeverity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warning => "WARN",
            Self::Info => "INFO",
        }
    }
}

/// 单条结构化诊断（1 基行/列）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub file: Option<String>,
    pub line: usize,
    pub column: usize,
    pub severity: DiagnosticSeverity,
    /// 稳定诊断码，如 `HYUI001`。
    pub code: &'static str,
    pub message: String,
    pub hint: Option<String>,
}

impl Diagnostic {
    pub fn new(
        line: usize,
        column: usize,
        severity: DiagnosticSeverity,
        code: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self {
            file: None,
            line,
            column,
            severity,
            code,
            message: message.into(),
            hint: None,
        }
    }

    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn is_error(&self) -> bool {
        self.severity == DiagnosticSeverity::Error
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{}:", file)?;
        }
        write!(
            f,
            "{}:{}: [{}][{}] {}",
            self.line,
            self.column,
            self.severity.as_str(),
            self.code,
            self.message
        )?;
        if let Some(hint) = &self.hint {
            write!(f, "（{}）", hint)?;
        }
        Ok(())
    }
}

/// 诊断集合。
#[derive(Debug, Clone, Default)]
pub struct Diagnostics {
    pub items: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, d: Diagnostic) {
        self.items.push(d);
    }

    pub fn extend(&mut self, other: impl IntoIterator<Item = Diagnostic>) {
        self.items.extend(other);
    }

    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.items.iter().filter(|d| d.is_error())
    }

    pub fn warnings(&self) -> impl Iterator<Item = &Diagnostic> {
        self.items
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Warning)
    }

    pub fn has_errors(&self) -> bool {
        self.items.iter().any(|d| d.is_error())
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 将集合内所有诊断绑定源文件路径（便于跨文件聚合时统一标注）。
    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        let file = file.into();
        for d in &mut self.items {
            if d.file.is_none() {
                d.file = Some(file.clone());
            }
        }
        self
    }
}

/// 由字节偏移计算 1 基行列（按字符计数，与 [`super::ast::Tok::line_col`] 同口径）。
pub fn line_col(src: &str, byte_offset: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, ch) in src.char_indices() {
        if i >= byte_offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

/// 结构层诊断：花括号配平 + `{{...}}` 插值闭合，**收集全部错误不早退**。
///
/// 与 [`super::tokenizer::validate_layout_structure`] 使用同一个 logos 词法器，
/// 故字符串字面量、反引号模板、注释中的花括号不会被误计。
pub fn diagnose_structure(src: &str) -> Diagnostics {
    let mut out = Diagnostics::new();
    let mut lex = RawToken::lexer(src);
    let mut depth: i32 = 0;
    let mut interp_open = false;
    let mut interp_start: usize = 0;

    while let Some(result) = lex.next() {
        let span = lex.span();
        let raw = match result {
            Ok(r) => r,
            Err(_) => {
                let bad = lex.slice();
                let (line, column) = line_col(src, span.start);
                if bad.contains("{{") {
                    out.push(
                        Diagnostic::new(
                            line,
                            column,
                            DiagnosticSeverity::Error,
                            "HYUI003",
                            format!("未闭合的 '{{{{' 插值（词法器无法解析 '{}'）", bad),
                        )
                        .with_hint("补齐 '}}' 或检查表达式内的花括号"),
                    );
                }
                continue;
            }
        };
        match raw {
            RawToken::LBrace => depth += 1,
            RawToken::RBrace => {
                depth -= 1;
                if depth < 0 {
                    let (line, column) = line_col(src, span.start);
                    out.push(Diagnostic::new(
                        line,
                        column,
                        DiagnosticSeverity::Error,
                        "HYUI001",
                        "多余的 '}'（组件收尾多于开始）",
                    ));
                    depth = 0; // 复位以继续收集后续错误
                }
            }
            RawToken::InterpolationStart => {
                if interp_open {
                    let (line, column) = line_col(src, span.start);
                    out.push(Diagnostic::new(
                        line,
                        column,
                        DiagnosticSeverity::Error,
                        "HYUI004",
                        "嵌套的 '{{'（表达式内不得再开插值）",
                    ));
                } else {
                    interp_open = true;
                    interp_start = span.start;
                }
            }
            RawToken::InterpolationEnd => {
                if !interp_open {
                    let (line, column) = line_col(src, span.start);
                    out.push(Diagnostic::new(
                        line,
                        column,
                        DiagnosticSeverity::Error,
                        "HYUI005",
                        "多余的 '}}'",
                    ));
                } else {
                    interp_open = false;
                }
            }
            RawToken::InterpRaw => {
                // 主词法器已完整匹配 `{{...}}`，无需额外处理。
                let _ = ();
            }
            _ => {}
        }
    }
    if interp_open {
        let (line, column) = line_col(src, interp_start);
        out.push(Diagnostic::new(
            line,
            column,
            DiagnosticSeverity::Error,
            "HYUI003",
            "存在未闭合的 '{{' 插值",
        ));
    }
    if depth > 0 {
        let (line, column) = line_col(src, src.len().saturating_sub(1));
        out.push(Diagnostic::new(
            line,
            column,
            DiagnosticSeverity::Error,
            "HYUI002",
            format!("文件结尾：缺少 {} 个 '}}'（组件未闭合）", depth),
        ));
    }
    out
}

/// 完整源文本诊断 = 结构层 + CST 层，一次返回全部问题。
///
/// 结构层存在错误时跳过 CST 层，避免在破损文本上产生噪声。
pub fn diagnose_source(src: &str) -> Diagnostics {
    let mut out = diagnose_structure(src);
    if out.has_errors() {
        return out;
    }
    let doc = UiDocument::parse(src);
    for root in &doc.roots {
        diagnose_node(root, src, &mut out);
    }
    out
}

fn diagnose_node(node: &UiNode, src: &str, out: &mut Diagnostics) {
    let mut seen: Vec<String> = Vec::new();
    for item in &node.items {
        match item {
            Item::Attr(attr) => {
                let key = attr.name();
                if seen.iter().any(|k| k == key) {
                    let (line, column) = attr.key.line_col(src);
                    out.push(
                        Diagnostic::new(
                            line,
                            column,
                            DiagnosticSeverity::Warning,
                            "HYUI013",
                            format!("重复属性 `{}`", key),
                        )
                        .with_hint("后一个同名属性将覆盖前一个"),
                    );
                } else {
                    seen.push(key.to_string());
                }
                diagnose_attr(attr, src, out);
            }
            Item::Child(child) => diagnose_node(child, src, out),
            Item::Pseudo(pseudo) => diagnose_pseudo(pseudo, src, out),
        }
    }
}

fn diagnose_pseudo(pseudo: &Pseudo, src: &str, out: &mut Diagnostics) {
    let mut seen: Vec<String> = Vec::new();
    for item in &pseudo.items {
        if let Item::Attr(attr) = item {
            let key = attr.name();
            if seen.iter().any(|k| k == key) {
                let (line, column) = attr.key.line_col(src);
                out.push(Diagnostic::new(
                    line,
                    column,
                    DiagnosticSeverity::Warning,
                    "HYUI013",
                    format!("伪类 `:{}` 内重复属性 `{}`", pseudo.name.text, key),
                ));
            } else {
                seen.push(key.to_string());
            }
            diagnose_attr(attr, src, out);
        }
    }
}

fn diagnose_attr(attr: &super::ast::Attr, src: &str, out: &mut Diagnostics) {
    // 颜色属性无值：常见成因是 `#` 后非十六进制被 DSL 当成行注释吞掉（如 `#gg0011`）。
    if attr.name().contains("color") && attr.value.is_empty() {
        let (line, column) = attr.key.line_col(src);
        out.push(
            Diagnostic::new(
                line,
                column,
                DiagnosticSeverity::Error,
                "HYUI014",
                format!("颜色属性 `{}` 缺少有效值", attr.name()),
            )
            .with_hint("检查颜色值是否误写成 # 注释（如 #gg0011）或使用 #rrggbb"),
        );
    }
    for tok in &attr.value {
        let (line, column) = tok.line_col(src);
        match tok.kind {
            super::ast::TokKind::Str | super::ast::TokKind::Template => {}
            super::ast::TokKind::Word => {
                let text = tok.text.as_str();
                // 颜色字面量（#开头）严格校验，避免 `#gg0011` 之类静默失效。
                if text.starts_with('#') && crate::style::color::Color::parse(text).is_err() {
                    out.push(
                        Diagnostic::new(
                            line,
                            column,
                            DiagnosticSeverity::Error,
                            "HYUI010",
                            format!("非法颜色字面量 `{}`", text),
                        )
                        .with_hint("使用 #rgb / #rrggbb / #rrggbbaa 格式"),
                    );
                }
                // 数字 + 未知单位（如 `12pxx`）。
                if let Some((num, unit)) = split_number_unit(text)
                    && !matches!(unit, "px" | "dp" | "sp" | "em" | "rem" | "vw" | "vh" | "%")
                {
                    let _ = num;
                    out.push(
                        Diagnostic::new(
                            line,
                            column,
                            DiagnosticSeverity::Warning,
                            "HYUI011",
                            format!("未识别的长度单位 `{}`（值 `{}`）", unit, text),
                        )
                        .with_hint("常用单位：px / dp / sp / %"),
                    );
                }
            }
            super::ast::TokKind::Interp => {
                // `{{ expr }}`：检查括号与引号配平。
                let inner = tok
                    .text
                    .strip_prefix("{{")
                    .and_then(|s| s.strip_suffix("}}"))
                    .unwrap_or(&tok.text);
                let mut paren = 0i32;
                let mut quote: Option<char> = None;
                for ch in inner.chars() {
                    match quote {
                        Some(q) if q == ch => quote = None,
                        Some(_) => {}
                        None if ch == '\'' || ch == '"' => quote = Some(ch),
                        None if ch == '(' => paren += 1,
                        None if ch == ')' => {
                            paren -= 1;
                            if paren < 0 {
                                out.push(Diagnostic::new(
                                    line,
                                    column,
                                    DiagnosticSeverity::Warning,
                                    "HYUI012",
                                    format!("插值 `{}` 中括号不配平（多余的 ')'）", tok.text),
                                ));
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                if paren != 0 || quote.is_some() {
                    out.push(
                        Diagnostic::new(
                            line,
                            column,
                            DiagnosticSeverity::Warning,
                            "HYUI012",
                            format!("插值 `{}` 中括号或引号未闭合", tok.text),
                        )
                        .with_hint("检查 '(' / ')' 与引号是否成对"),
                    );
                }
            }
            _ => {}
        }
    }
}

/// 拆出 `数字 + 单位`（如 `12.5px` → `("12.5", "px")`）。
fn split_number_unit(text: &str) -> Option<(&str, &str)> {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        i += 1;
    }
    let mut digits = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 || i >= bytes.len() || i == bytes.len() {
        return None;
    }
    let unit = &text[i..];
    if unit.is_empty() || !unit.chars().all(|c| c.is_ascii_alphanumeric() || c == '%') {
        return None;
    }
    Some((&text[..i], unit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structure_reports_all_errors_with_line_col() {
        let src = "Button {\n  text: \"ok\"\n}\n}\nLabel {\n  width: {{a}\n}\n";
        let d = diagnose_source(src);
        assert!(d.has_errors());
        // 多余 '}'（第 4 行）+ 未闭合插值（第 6 行）
        assert!(d.items.iter().any(|x| x.code == "HYUI001" && x.line == 4));
        assert!(d.items.iter().any(|x| x.code == "HYUI003" && x.line == 6));
    }

    #[test]
    fn missing_brace_reports_eof_location() {
        let src = "Window {\n  Button {\n    text: \"x\"\n  }\n";
        let d = diagnose_source(src);
        assert_eq!(d.errors().count(), 1);
        assert_eq!(d.items[0].code, "HYUI002");
        assert!(d.items[0].message.contains("缺少 1 个"));
    }

    #[test]
    fn cst_checks_color_unit_and_duplicate_attrs() {
        let src = "Button {\n  background-color: #12345\n  border-color: #gg0011\n  width: 12pxx\n  text: \"a\"\n  text: \"b\"\n}\n";
        let d = diagnose_source(src);
        assert!(d.items.iter().any(|x| x.code == "HYUI010" && x.line == 2));
        assert!(d.items.iter().any(|x| x.code == "HYUI014" && x.line == 3));
        assert!(d.items.iter().any(|x| x.code == "HYUI011" && x.line == 4));
        assert!(d.items.iter().any(|x| x.code == "HYUI013" && x.line == 6));
        assert_eq!(d.errors().count(), 2);
    }

    #[test]
    fn valid_document_has_no_diagnostics() {
        let src = "Window {\n  Button {\n    text: \"确定\"\n    background-color: #18A058\n    width: 120px\n    @click: \"on_ok\"\n  }\n}\n";
        let d = diagnose_source(src);
        assert!(d.is_empty(), "{:?}", d.items);
    }

    #[test]
    fn display_includes_severity_code_and_hint() {
        let d = Diagnostic::new(3, 7, DiagnosticSeverity::Error, "HYUI010", "非法颜色")
            .with_file("a.ui")
            .with_hint("使用 #rrggbb");
        assert_eq!(d.to_string(), "a.ui:3:7: [ERROR][HYUI010] 非法颜色（使用 #rrggbb）");
    }
}
