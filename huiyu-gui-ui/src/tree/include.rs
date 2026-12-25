//! UI 文件 `Include` 标签展开模块
//!
//! 提供在 `.ui` 文件中通过 `Include` 标签引用（复用）其它 `.ui` 文件内容的能力。
//! 该展开以【纯文本替换】方式实现，供两处共用：
//! - 编译期：`huiyu-gui-macros` 的 `#[view]` 宏烤入 `ui_str` 前调用（[`expand_includes`]）；
//! - 运行期：热重载 `reload_ui()` 读盘后调用（[`expand_includes_from_file`]）。
//!
//! # 语法
//! ```text
//! Include { src: "common/header.ui" }   # 也可用 file / path 作为键
//! Include { "common/header.ui" }         # 省略键的简写
//!
//! # 带 slot（参数化占位 + 内容插槽）
//! Include {
//!     src: "common/setting_tabs.ui"
//!     active: "critical"                 # 模板里的 {{active}} 就地替换
//!     content: {                         # 模板里的 {{content}} 替换为子树文本
//!         Label { text: "正文" }
//!     }
//! }
//! Include { src: "common/shell.ui" } {   # 匿名 slot → 模板里的 {{slot}}
//!     Label { text: "正文" }
//! }
//!
//! # 条件占位（按 slot 值选择属性片段）
//! {{if active == "critical"}}font-weight: bold color: #409EFF{{else}}color: #606266{{end}}
//! ```
//!
//! `src` 路径【相对于当前 .ui 文件所在目录】解析（类似 C 的 `#include`），
//! 支持递归展开被引用文件内的 `Include`，并以规范化路径集防止循环引用，
//! 同时设有递归深度上限作为兜底保护。
//!
//! # slot 语义
//! - 实参 `key: value`（值可为带引号字符串、裸字面量、`{{view_field}}` 插值，或 `{ ... }` 子树），
//!   在被引用文件文本中单遍替换 `{{key}}`；未命中的 `{{...}}` 原样保留，交宿主 View 运行期绑定。
//! - 替换发生在文本内联之前，因此 `@click` handler 与 `{{}}` 绑定收集（编译期宏）天然覆盖展开结果。
//! - slot 不跨层自动继承：嵌套 `Include` 需显式透传（外层已把 `{{key}}` 替换成实参，自然完成传递）。
//! - 条件占位 `{{if key == "value"}}...{{else}}...{{end}}`（`!=` 亦可用，`{{else}}` 可省，
//!   支持嵌套）按实参值选中分支；`{{else}}` 缺省时未命中产出空串，支持把可选属性整段开关。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use regex::Regex;

/// 递归展开深度上限，作为循环/失控保护的兜底。
const MAX_INCLUDE_DEPTH: u32 = 32;

/// 匹配 `Include` 标签块起始（`Include` + 空白 + 左花括号 `{`）的正则。
///
/// `caps.end()` 即 `{` 之后的位置，块体从该位置起通过花括号配平截取。
/// `\b` 保证不会命中 `MyInclude {` 这类以标识符结尾的标签名；注释与字符串字面量内的命中由
/// [`is_inside_comment_or_string`] 在调用处过滤。
fn include_block_regex() -> Regex {
    Regex::new(r"(?xi) \b Include \s* \{").expect("valid include regex")
}

/// 判断 `pos` 是否落在行注释（`#` 或 `//`）或字符串/模板字面量内。
/// 供 `Include` 扫描过滤注释与字符串里的示例文本，避免 `Include { ... }` 被误展开。
fn is_inside_comment_or_string(s: &str, pos: usize) -> bool {
    let line_start = s[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line = &s[line_start..pos];
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let mut in_string = false;
    while i < bytes.len() {
        match bytes[i] {
            b'"' | b'`' => {
                let quote = bytes[i];
                i += 1;
                in_string = true;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i = (i + 2).min(bytes.len());
                    } else if bytes[i] == quote {
                        i += 1;
                        in_string = false;
                        break;
                    } else {
                        i += 1;
                    }
                }
            }
            b'/' if !in_string && bytes.get(i + 1) == Some(&b'/') => return true,
            b'#' if !in_string && !looks_like_color(&line[i + 1..]) => return true,
            _ => i += 1,
        }
    }
    in_string
}

/// 匹配 `TabPage {` / `TabItem {` 块起始（左侧非标识符字符），供 `src: "ui/xxx"` 视图内联。
fn tab_page_view_regex() -> Regex {
    Regex::new(r"(?xi) \b(TabPage|TabItem) \s* \{").expect("valid tab page regex")
}

/// 从 `TabPage`/`TabItem` 块体中取 `src` / `view` 路径及其在块体内的字节范围，
/// 以便内联子视图 UI 时把该属性行移除（避免建件器把路径当普通属性）。
fn extract_tab_page_src(body: &str) -> Option<(String, (usize, usize))> {
    let bytes = body.as_bytes();
    let mut i = 0usize;
    while i < body.len() {
        match bytes[i] {
            b'"' | b'`' => {
                let _ = parse_quoted(body, &mut i);
                continue;
            }
            b'#' if (i == 0 || bytes[i - 1].is_ascii_whitespace())
                && !looks_like_color(&body[i + 1..]) =>
            {
                while i < body.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            _ => {}
        }
        let rest = &body[i..];
        if i == 0 || bytes[i - 1].is_ascii_whitespace() {
            for key in ["src", "view"] {
                if let Some(after_key) = rest.strip_prefix(key) {
                    let after_key = after_key.trim_start();
                    if let Some(after_colon) = after_key.strip_prefix(':') {
                        let val_rel = rest.len() - after_colon.trim_start().len();
                        let mut k = i + val_rel;
                        if k < body.len() && (bytes[k] == b'"' || bytes[k] == b'`')
                            && let Ok(src) = parse_quoted(body, &mut k) {
                                let mut end = k;
                                while end < body.len()
                                    && matches!(bytes[end], b' ' | b'\t' | b',')
                                {
                                    end += 1;
                                }
                                return Some((src, (i, end)));
                            }
                    }
                }
            }
        }
        let ch = rest.chars().next().unwrap();
        i += ch.len_utf8();
    }
    None
}

/// 解析 `Include { ... }` 得到的路径与 slot 实参表。
struct IncludeArgs {
    src: String,
    slots: HashMap<String, String>,
}

/// 判断 `#` 之后是否进入颜色字面量（首字符为十六进制数字），与 `tokenizer` 的
/// `#[logos(skip r"#[^0-9a-fA-F][^\n]*")]` 口径严格一致：
/// `#` 后紧跟 hex 字符一律按颜色处理（非法位数由 tokenizer 报诊断），
/// 注释须以 `#` + 非 hex 字符（通常是空格）或 `//` 开头。
fn looks_like_color(rest: &str) -> bool {
    rest.bytes().next().is_some_and(|b| b.is_ascii_hexdigit())
}

/// 跳过空白与 `#` 行注释（不把 `#409EFF` 这类颜色值当注释）。
fn skip_ws_and_comments(s: &str, i: &mut usize) {
    let bytes = s.as_bytes();
    loop {
        while *i < s.len() && bytes[*i].is_ascii_whitespace() {
            *i += 1;
        }
        if *i < s.len()
            && ((bytes[*i] == b'#' && !looks_like_color(&s[*i + 1..]))
                || (bytes[*i] == b'/' && bytes.get(*i + 1) == Some(&b'/')))
        {
            while *i < s.len() && bytes[*i] != b'\n' {
                *i += 1;
            }
            continue;
        }
        break;
    }
}

/// 读一个带引号字符串（支持 `\"` 转义），`*i` 停在闭合引号之后。
fn parse_quoted(s: &str, i: &mut usize) -> Result<String, String> {
    let quote = s[*i..].chars().next().unwrap();
    *i += quote.len_utf8();
    let mut out = String::new();
    while *i < s.len() {
        let ch = s[*i..].chars().next().unwrap();
        *i += ch.len_utf8();
        if ch == '\\' && *i < s.len() {
            let escaped = s[*i..].chars().next().unwrap();
            *i += escaped.len_utf8();
            out.push(escaped);
        } else if ch == quote {
            return Ok(out);
        } else {
            out.push(ch);
        }
    }
    Err("Invalid Include: unterminated string literal".to_string())
}

/// 从已消耗的 `{` 之后开始截取花括号配平的块体，返回 `(块体内容, 右花括号之后的位置)`。
///
/// 跳过字符串/反引号模板串与 `#` 行注释，故 `{ ... }` 内容槽里的子树花括号不会提前截断块体。
fn extract_brace_body_after_open(after_open: &str) -> Option<(String, usize)> {
    let bytes = after_open.as_bytes();
    let mut depth = 1usize;
    let mut i = 0usize;
    while i < after_open.len() {
        let c = bytes[i];
        match c {
            b'"' | b'`' => {
                if parse_quoted(after_open, &mut i).is_err() {
                    return None;
                }
            }
            b'#' if (i == 0 || bytes[i - 1].is_ascii_whitespace())
                && !looks_like_color(&after_open[i + 1..]) =>
            {
                while i < after_open.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                i += 1;
                if depth == 0 {
                    return Some((after_open[..i - 1].to_string(), i));
                }
            }
            _ => {
                let ch = after_open[i..].chars().next().unwrap();
                i += ch.len_utf8();
            }
        }
    }
    None
}

/// 从 `{` 开始截取花括号配平的块体，返回 `(不含外层花括号的内容, 结束位置)`。
fn extract_brace_block(remainder: &str) -> Option<(String, usize)> {
    if !remainder.starts_with('{') {
        return None;
    }
    let (body, end) = extract_brace_body_after_open(&remainder[1..])?;
    Some((body, end + 1))
}

/// 解析 `Include { ... }` 块体：路径 + 任意 `key: value` slot 实参。
///
/// 兼容旧写法 `src: "path.ui"`（或 `file` / `path`）与整块简写 `"path.ui"`。
/// 值形态：
/// - `"文本"`：带引号字符串（去掉引号存入 slot 表）；
/// - `{ ... }`：子树内容槽（非 `{{` 插值时）；
/// - `{{field}}`：运行期绑定插值，原样透传；
/// - 裸字面量（如 `critical`、`20px`、`#409EFF`）。
fn parse_include_args(body: &str) -> Result<IncludeArgs, String> {
    let mut slots = HashMap::new();
    let trimmed = body.trim();
    // 简写：整块体即为被双引号包裹的路径
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        return Ok(IncludeArgs {
            src: trimmed[1..trimmed.len() - 1].to_string(),
            slots,
        });
    }

    let mut src: Option<String> = None;
    let bytes = trimmed.as_bytes();
    let mut i = 0usize;
    while i < trimmed.len() {
        skip_ws_and_comments(trimmed, &mut i);
        if i >= trimmed.len() {
            break;
        }
        let key_start = i;
        while i < trimmed.len()
            && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-')
        {
            i += 1;
        }
        if key_start == i {
            return Err(format!(
                "Invalid Include: unexpected character '{}' in `Include {{ {} }}`",
                &trimmed[i..].chars().next().unwrap(),
                body
            ));
        }
        let key = &trimmed[key_start..i];
        skip_ws_and_comments(trimmed, &mut i);
        if i >= trimmed.len() || bytes[i] != b':' {
            return Err(format!(
                "Invalid Include: expected ':' after '{}' in `Include {{ {} }}`",
                key, body
            ));
        }
        i += 1;
        skip_ws_and_comments(trimmed, &mut i);
        if i >= trimmed.len() {
            return Err(format!("Invalid Include: missing value for '{}'", key));
        }
        let val = if bytes[i] == b'"' || bytes[i] == b'\'' {
            parse_quoted(trimmed, &mut i)?
        } else if trimmed[i..].starts_with("{{") {
            let end = trimmed[i..]
                .find("}}")
                .ok_or_else(|| "Invalid Include: unclosed interpolation '{{'".to_string())?;
            let v = trimmed[i..i + end + 2].to_string();
            i += end + 2;
            v
        } else if bytes[i] == b'{' {
            let (inner, end) = extract_brace_block(&trimmed[i..]).ok_or_else(|| {
                format!("Invalid Include: unclosed slot block for '{}'", key)
            })?;
            i += end;
            inner.trim().to_string()
        } else {
            let start = i;
            while i < trimmed.len()
                && !bytes[i].is_ascii_whitespace()
                && bytes[i] != b','
            {
                i += 1;
            }
            trimmed[start..i].to_string()
        };
        if matches!(key, "src" | "file" | "path") {
            src = Some(val);
        } else {
            slots.insert(key.to_string(), val);
        }
        skip_ws_and_comments(trimmed, &mut i);
        if i < trimmed.len() && bytes[i] == b',' {
            i += 1;
        }
    }
    let src = src.ok_or_else(|| {
        format!(
            "Invalid Include: expected `Include {{ src: \"path.ui\" }}` or `Include {{ \"path.ui\" }}`, got `Include {{ {} }}`",
            body
        )
    })?;
    Ok(IncludeArgs { src, slots })
}

/// 检测 `Include { ... }` 后紧跟的匿名内容槽 `{ ... }`，返回 `(内容, 结束位置)`。
///
/// 允许中间夹空白与 `#` 注释行；不把 `{{...}}` 插值误判成匿名槽。
fn take_anonymous_slot(s: &str, from: usize) -> Result<Option<(String, usize)>, String> {
    let mut i = from;
    skip_ws_and_comments(s, &mut i);
    if !s[i..].starts_with('{') || s[i..].starts_with("{{") {
        return Ok(None);
    }
    let (body, end) = extract_brace_block(&s[i..]).ok_or_else(|| {
        "Malformed Include: missing closing '}' for anonymous slot".to_string()
    })?;
    Ok(Some((body.trim().to_string(), i + end)))
}

/// 条件占位谓词：`{{if key == "value"}}` / `{{if key != "value"}}`。
struct IfCond {
    key: String,
    value: String,
    negated: bool,
}

impl IfCond {
    fn matches(&self, slots: &HashMap<String, String>) -> bool {
        let eq = slots.get(&self.key).is_some_and(|v| v == &self.value);
        if self.negated { !eq } else { eq }
    }
}

/// 解析 `if key == "value"` 或 `if key != "value"`（引号可省）。
fn parse_if_expr(expr: &str) -> Option<IfCond> {
    let body = expr.strip_prefix("if")?.trim_start();
    let (negated, (lhs, rhs)) = if let Some(parts) = body.split_once("!=") {
        (true, parts)
    } else {
        (false, body.split_once("==")?)
    };
    let key = lhs.trim();
    if key.is_empty()
        || !key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    let mut value = rhs.trim();
    if value.len() >= 2
        && ((value.starts_with('"') && value.ends_with('"'))
            || (value.starts_with('\'') && value.ends_with('\'')))
    {
        value = &value[1..value.len() - 1];
    }
    Some(IfCond {
        key: key.to_string(),
        value: value.to_string(),
        negated,
    })
}

/// 从 `{{if ...}}` 之后切出 then / else 分支，返回 `(then, else, 消费长度)`。
/// 支持嵌套条件块；找不到配平 `{{end}}` 时返回 `None`。
fn split_if_branches(tail: &str) -> Option<(&str, &str, usize)> {
    let mut depth = 1usize;
    let mut else_bounds: Option<(usize, usize)> = None; // (token_start, token_end)
    let mut cursor = 0usize;
    while let Some(rel) = tail[cursor..].find("{{") {
        let open = cursor + rel;
        let after = &tail[open + 2..];
        let close = after.find("}}")?;
        let expr = after[..close].trim();
        let token_end = open + 2 + close + 2;
        if parse_if_expr(expr).is_some() {
            depth += 1;
        } else if expr == "else" && depth == 1 && else_bounds.is_none() {
            else_bounds = Some((open, token_end));
        } else if expr == "end" {
            depth -= 1;
            if depth == 0 {
                let then_part = &tail[..else_bounds.map(|(s, _)| s).unwrap_or(open)];
                let else_part = else_bounds.map(|(_, e)| &tail[e..open]).unwrap_or("");
                return Some((then_part, else_part, token_end));
            }
        }
        cursor = token_end;
    }
    None
}

/// 在被引用文件文本中应用条件占位与 `{{key}}` 占位。
///
/// 条件块 `{{if key == "value"}}...{{else}}...{{end}}` 按实参选择分支，分支内可继续嵌套条件；
/// 扫描是单遍的：实参值自身的 `{{view_field}}` 不会再被替换，可自然透传运行期绑定。
fn apply_slots(template: &str, slots: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        let after = &rest[open + 2..];
        let close = if let Some(c) = after.find("}}") { c } else {
            out.push_str(&rest[..open]);
            out.push_str("{{");
            out.push_str(after);
            return out;
        };
        let expr = after[..close].trim();
        out.push_str(&rest[..open]);
        if let Some(cond) = parse_if_expr(expr) {
            let tail = &after[close + 2..];
            if let Some((then_part, else_part, consumed)) = split_if_branches(tail) {
                let chosen = if cond.matches(slots) { then_part } else { else_part };
                out.push_str(&apply_slots(chosen, slots));
                rest = &tail[consumed..];
            } else {
                // 未配平的条件块原样保留，交结构校验报错。
                out.push_str("{{");
                out.push_str(&after[..close]);
                out.push_str("}}");
                rest = tail;
            }
        } else if let Some(val) = slots.get(expr) {
            out.push_str(val);
            rest = &after[close + 2..];
        } else {
            out.push_str("{{");
            out.push_str(&after[..close]);
            out.push_str("}}");
            rest = &after[close + 2..];
        }
    }
    out.push_str(rest);
    out
}

/// 基于文件系统的读取器：规范化路径后读盘。
fn fs_reader(path: &Path) -> std::io::Result<String> {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    std::fs::read_to_string(&canonical)
}

/// 计算规范化路径（用于循环检测）；无法访问时退回原始路径字符串。
fn normalize_key(path: &Path) -> String {
    path.canonicalize()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string_lossy().into_owned())
}

/// 从磁盘读取 `main_path` 指向的 `.ui` 文件并展开其中所有 `Include` 标签。
///
/// `Include` 的相对路径以 `main_path` 所在目录为基准解析。
/// 供运行期热重载（已知文件路径）直接调用。
pub fn expand_includes_from_file(main_path: &Path) -> Result<String, String> {
    let content = fs_reader(main_path).map_err(|e| {
        format!("Failed to read UI file '{}': {}", main_path.display(), e)
    })?;
    let base_dir = main_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    expand_includes(&content, &base_dir)
}

/// 展开 `content` 中的全部 `Include` 标签，`base_dir` 为相对路径解析基准目录。
///
/// 使用真实文件系统读取被引用文件。展开结果作为纯文本内联替换原 `Include` 块。
pub fn expand_includes(content: &str, base_dir: &Path) -> Result<String, String> {
    let reader: fn(&Path) -> std::io::Result<String> = fs_reader;
    let normalizer: fn(&Path) -> String = normalize_key;
    expand_impl(content, base_dir, &reader, &normalizer, &mut HashSet::new(), 0, &mut None)
}

/// [`expand_includes`] 的**依赖追踪**版本。
///
/// 除展开结果外，额外交出本次展开**实际读过的每一个 `.ui` 文件绝对路径**（含递归层，不含主文件
/// 自身——调用方本就知道主文件路径）。存在理由：`#[view]` 宏在展开期读盘并内联 `.ui`，
/// proc-macro 发不出 `cargo:rerun-if-changed`，于是「只改 `.ui`」对 cargo 增量完全不可见——
/// 编译成功、无警告、运行的却是旧布局（静默陈旧）。宏侧拿到这份清单后为每个文件生成一条
/// `include_bytes!` 引用，即可复用 rustc 的 `dep-info` 依赖追踪：改任一 `.ui`（包括被
/// `Include` 引进去的那层）都会触发重编译。不这么做的话，只跟踪主文件仍会漏掉公共片段文件。
pub fn expand_includes_with_deps(content: &str, base_dir: &Path, deps: &mut Vec<PathBuf>) -> Result<String, String> {
    let reader: fn(&Path) -> std::io::Result<String> = fs_reader;
    let normalizer: fn(&Path) -> String = normalize_key;
    expand_impl(content, base_dir, &reader, &normalizer, &mut HashSet::new(), 0, &mut Some(deps))
}

/// [`expand_includes`] 的内存可注入版本，便于单元测试（无需真实磁盘）。
///
/// `reader` / `normalizer` 允许由测试提供内存实现。
pub fn expand_includes_with(
    content: &str,
    base_dir: &Path,
    reader: impl Fn(&Path) -> std::io::Result<String>,
    normalizer: impl Fn(&Path) -> String,
) -> Result<String, String> {
    expand_impl(content, base_dir, &reader, &normalizer, &mut HashSet::new(), 0, &mut None)
}

/// 文件读取器与路径规范化器的trait对象别名，避免递归时泛型类型爆炸。
type Reader<'a> = &'a dyn Fn(&Path) -> std::io::Result<String>;
type Normalizer<'a> = &'a dyn Fn(&Path) -> String;

/// 解析 `TabPage { src: "ui/xxx" }` 的目标视图路径：
/// 依次尝试当前目录、`ui/` 前缀剥离后的当前目录、上一级目录，取首个可读候选。
fn resolve_view_path(
    base_dir: &Path,
    src: &str,
    reader: Reader,
) -> Result<(PathBuf, String), String> {
    let trimmed = src.strip_prefix("ui/").or_else(|| src.strip_prefix("assets/ui/")).unwrap_or(src);
    let parent = base_dir.parent().unwrap_or(base_dir);
    let mut candidates = Vec::new();
    for raw in [
        base_dir.join(src),
        parent.join(src),
        base_dir.join(trimmed),
        parent.join(trimmed),
    ] {
        let s = raw.to_string_lossy().into_owned();
        if s.ends_with(".ui") {
            candidates.push(PathBuf::from(s));
        } else {
            candidates.push(PathBuf::from(format!("{}.ui", s)));
        }
    }
    let mut first_err = String::new();
    for path in &candidates {
        match reader(path) {
            Ok(_) => return Ok((path.clone(), path.to_string_lossy().replace('\\', "/"))),
            Err(e) => {
                if first_err.is_empty() {
                    first_err = format!("Failed to read tab page view '{}': {}", path.display(), e);
                }
            }
        }
    }
    Err(first_err)
}

/// 展开 `TabPage`/`TabItem` 的 `src` / `view` 视图内联：把目标 `.ui` 的文本递归展开后
/// 追加为该页的内容子树，并移除 `src`/`view` 属性。与 `Include` 共用同一套 reader/deps，
/// 因此编译期 `#[view]` 的 `include_bytes!` 依赖追踪与热重载自动覆盖。
fn expand_tab_page_views(
    content: &str,
    base_dir: &Path,
    reader: Reader,
    normalizer: Normalizer,
    visited: &mut HashSet<String>,
    depth: u32,
    deps: &mut Option<&mut Vec<PathBuf>>,
) -> Result<String, String> {
    let re = tab_page_view_regex();
    let mut result = content.to_string();
    let mut cursor = 0usize;
    while let Some(caps) = re.find(&result[cursor..]) {
        let whole_start = cursor + caps.start();
        let brace_end = caps.end() + cursor;
        let prev_ident = whole_start > 0
            && result.as_bytes()[whole_start - 1].is_ascii_alphanumeric()
            || whole_start > 0 && result.as_bytes()[whole_start - 1] == b'_';
        if prev_ident {
            cursor = brace_end;
            continue;
        }
        let Some((body, body_end)) = extract_brace_body_after_open(&result[brace_end..]) else {
            cursor = brace_end;
            continue;
        };
        let block_end = brace_end + body_end;
        let Some((src, (s0, s1))) = extract_tab_page_src(&body) else {
            cursor = block_end;
            continue;
        };
        let (path, raw_key) = resolve_view_path(base_dir, &src, reader)?;
        let key = normalizer(&path);
        if !visited.insert(key.clone()) {
            return Err(format!("Circular tab page view detected: '{}'", raw_key));
        }
        let view_text = reader(&path)
            .map_err(|e| format!("Failed to read tab page view '{}': {}", path.display(), e))?;
        if let Some(deps) = deps.as_mut() {
            let dep = path.canonicalize().unwrap_or_else(|_| path.clone());
            if !deps.iter().any(|p| p == &dep) {
                deps.push(dep);
            }
        }
        let mut new_body = String::from(&body[..s0]);
        new_body.push_str(&body[s1..]);
        let view_expanded = expand_impl(
            &view_text,
            path.parent().unwrap_or(base_dir),
            reader,
            normalizer,
            visited,
            depth + 1,
            deps,
        )?;
        visited.remove(&key);
        if !view_expanded.trim().is_empty() {
            if !new_body.trim_end().is_empty() {
                new_body.push('\n');
            }
            new_body.push_str(&view_expanded);
        }
        let mut repl = String::new();
        repl.push_str(&result[whole_start..brace_end]);
        repl.push_str(&new_body);
        // 换行隔开子视图末尾 `}` 与 TabPage 自身 `}`，避免 DSL 词法器把 `}}` 判成多余闭合
        repl.push('\n');
        repl.push('}');
        // `block_end` 已含右花括号，由 repl 末尾补回
        result.replace_range(whole_start..block_end, &repl);
        cursor = whole_start + repl.len();
    }
    Ok(result)
}

fn expand_impl(
    content: &str,
    base_dir: &Path,
    reader: Reader,
    normalizer: Normalizer,
    visited: &mut HashSet<String>,
    depth: u32,
    deps: &mut Option<&mut Vec<PathBuf>>,
) -> Result<String, String> {
    if depth > MAX_INCLUDE_DEPTH {
        return Err(format!(
            "Include recursion exceeded maximum depth of {}",
            MAX_INCLUDE_DEPTH
        ));
    }

    let mut result = expand_tab_page_views(
        content, base_dir, reader, normalizer, visited, depth, deps,
    )?;
    let block_re = include_block_regex();
    let mut cursor = 0usize;

    // 迭代查找 Include 块；每次将展开结果替换进结果串后，游标前进到替换内容之后，
    // 因此已展开内容不会被重复扫描，仅继续查找其后剩余的 Include。
    while let Some(caps) = block_re.find(&result[cursor..]) {
        let whole_start = cursor + caps.start();
        // 注释里写的示例 `Include { ... }` 不是真指令，跳过以免误展开或误报循环引用
        if is_inside_comment_or_string(&result, whole_start) {
            cursor = cursor + caps.end();
            continue;
        }
        let brace_end = caps.end() + cursor; // `{` 之后的位置

        let (body, body_end) = extract_brace_body_after_open(&result[brace_end..])
            .ok_or_else(|| "Malformed Include: missing closing '}'".to_string())?;
        let mut whole_end = brace_end + body_end; // 含右花括号

        let args = parse_include_args(&body)?;
        let mut slots = args.slots;

        // 匿名 slot：Include { src: "..." } { ...子树... }
        if let Some((anon, anon_end)) = take_anonymous_slot(&result, whole_end)? {
            slots.insert("slot".to_string(), anon);
            whole_end = anon_end;
        }

        let path = base_dir.join(&args.src);
        let key = normalizer(&path);
        if !visited.insert(key.clone()) {
            return Err(format!(
                "Circular include detected: '{}'",
                path.display()
            ));
        }

        // 内容槽来自宿主文件，其内部的 Include 以宿主目录为基准先展开，避免相对路径漂移。
        let slot_keys: Vec<String> = slots
            .iter()
            .filter(|(_, v)| v.contains("Include"))
            .map(|(k, _)| k.clone())
            .collect();
        for k in slot_keys {
            let expanded_slot = expand_impl(
                slots.get(&k).unwrap(),
                base_dir,
                reader,
                normalizer,
                visited,
                depth + 1,
                deps,
            )?;
            slots.insert(k, expanded_slot);
        }

        let included = reader(&path)
            .map_err(|e| format!("Failed to read included file '{}': {}", path.display(), e))?;
        // 依赖清单：记下本次真的读了哪个文件（能规范化则规范化，与 reader 的循环检测口径一致）。
        if let Some(deps) = deps.as_mut() {
            let dep = path.canonicalize().unwrap_or_else(|_| path.clone());
            if !deps.iter().any(|p| p == &dep) {
                deps.push(dep);
            }
        }
        // 单遍替换模板内的 {{key}}，再递归展开模板自身的 Include。
        let templated = apply_slots(&included, &slots);
        let included_expanded = expand_impl(
            &templated,
            path.parent().unwrap_or(base_dir),
            reader,
            normalizer,
            visited,
            depth + 1,
            deps,
        )?;

        visited.remove(&key);

        let inserted_len = included_expanded.len();
        result.replace_range(whole_start..whole_end, &included_expanded);
        cursor = whole_start + inserted_len;
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::io;
    use std::path::{Path, PathBuf};

    /// 内存文件系统读取器：以路径字符串为键查表。
    struct MemFs {
        files: HashMap<String, String>,
    }

    impl MemFs {
        fn reader(&self) -> impl Fn(&Path) -> io::Result<String> + '_ {
            move |p: &Path| {
                let key = p.to_string_lossy().replace('\\', "/");
                self.files
                    .get(&key)
                    .cloned()
                    .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "not found"))
            }
        }

        fn normalizer() -> impl Fn(&Path) -> String {
            |p: &Path| p.to_string_lossy().replace('\\', "/")
        }
    }

    fn base() -> PathBuf {
        PathBuf::from("assets")
    }

    #[test]
    fn expands_simple_include() {
        let fs = MemFs {
            files: [(
                "assets/header.ui".to_string(),
                "Label { text: \"hi\" }".to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let content = r#"Container { Include { src: "header.ui" } }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, r#"Container { Label { text: "hi" } }"#);
    }

    #[test]
    fn expands_keyless_shorthand_include() {
        let fs = MemFs {
            files: [(
                "assets/header.ui".to_string(),
                "L".to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let content = r#"Container { Include { "header.ui" } }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, "Container { L }");
    }

    #[test]
    fn expands_multiple_includes() {
        let fs = MemFs {
            files: [
                ("assets/a.ui".to_string(), "A".to_string()),
                ("assets/b.ui".to_string(), "B".to_string()),
            ]
            .into_iter()
            .collect(),
        };
        let content = r#"Container { Include { src: "a.ui" } Include { src: "b.ui" } }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, "Container { A B }");
    }

    #[test]
    fn expands_nested_include() {
        let fs = MemFs {
            files: [
                ("assets/outer.ui".to_string(), r#"Outer { Include { src: "inner.ui" } }"#.to_string()),
                ("assets/inner.ui".to_string(), "Inner".to_string()),
            ]
            .into_iter()
            .collect(),
        };
        let content = r#"Root { Include { src: "outer.ui" } }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, "Root { Outer { Inner } }");
    }

    #[test]
    fn detects_circular_include() {
        // a.ui 内含 Include b.ui（相对于 assets/sub），b.ui 内含 Include 回到 a.ui
        // 通过规范化路径形成同名键触发循环检测。
        let fs = MemFs {
            files: [
                ("assets/a.ui".to_string(), r#"Include { src: "sub/b.ui" }"#.to_string()),
                ("assets/sub/b.ui".to_string(), r#"Include { src: "../a.ui" }"#.to_string()),
            ]
            .into_iter()
            .collect(),
        };
        // 使用带 ".." 归一的 normalizer 模拟真实规范化
        let norm = |p: &Path| -> String {
            let s = p.to_string_lossy().replace("\\", "/");
            // 粗略归一 "./" 与 "sub/../"
            s.replace("sub/../", "")
        };
        let content = r#"Include { src: "a.ui" }"#;
        let err = expand_includes_with(content, &base(), fs.reader(), norm).unwrap_err();
        assert!(err.contains("Circular include"), "unexpected error: {}", err);
    }

    #[test]
    fn errors_on_missing_file() {
        let fs = MemFs { files: HashMap::new() };
        let content = r#"Include { src: "nope.ui" }"#;
        let err = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap_err();
        assert!(err.contains("Failed to read included file"), "unexpected: {}", err);
    }

    #[test]
    fn leaves_content_without_include_unchanged() {
        let fs = MemFs { files: HashMap::new() };
        let content = r#"Container { Label { text: "hello" } }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, content);
    }

    // ---- slot 能力门禁 ----

    #[test]
    fn substitutes_named_slots() {
        let fs = MemFs {
            files: [(
                "assets/tabs.ui".to_string(),
                r#"HLayout { Button { text: "{{label}}" active-value: "{{active}}" } }"#.to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let content = r#"Container { Include { src: "tabs.ui" label: "危急值维护" active: "critical" } }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(
            out,
            r#"Container { HLayout { Button { text: "危急值维护" active-value: "critical" } } }"#
        );
    }

    #[test]
    fn substitutes_named_slots_with_comma_and_comments() {
        let fs = MemFs {
            files: [(
                "assets/tabs.ui".to_string(),
                r#"Button { active-value: "{{active}}" color: {{color}} }"#.to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let content = r#"Container {
            Include {
                src: "tabs.ui", # 公共标签栏
                active: "critical",
                color: #409EFF
            }
        }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert!(out.contains(r#"active-value: "critical""#), "out: {}", out);
        assert!(out.contains("color: #409EFF"), "out: {}", out);
    }

    #[test]
    fn keeps_unmatched_interpolations_for_view_binding() {
        let fs = MemFs {
            files: [(
                "assets/card.ui".to_string(),
                r#"Label { text: "{{title}}：{{score}}" }"#.to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let content = r#"Include { src: "card.ui" title: "总分" }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, r#"Label { text: "总分：{{score}}" }"#);
    }

    #[test]
    fn passes_runtime_binding_through_without_resubstitution() {
        let fs = MemFs {
            files: [(
                "assets/card.ui".to_string(),
                r#"Label { text: {{title}} }"#.to_string(),
            )]
            .into_iter()
            .collect(),
        };
        // 实参是 {{score}}，模板占位是 {{title}}：单遍替换后应留下 {{score}}，不再被当作 title 二次替换
        let content = r#"Include { src: "card.ui" title: {{score}} }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, r#"Label { text: {{score}} }"#);
    }

    #[test]
    fn substitutes_content_slot_with_nested_braces_and_strings() {
        let fs = MemFs {
            files: [(
                "assets/shell.ui".to_string(),
                r#"VLayout { Include { src: "tabs.ui" } {{content}} }"#.to_string(),
            ), (
                "assets/tabs.ui".to_string(),
                r#"Button { text: "标签" }"#.to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let content = r#"Include {
            src: "shell.ui"
            content: {
                Label { text: "含 } 与 \"引号\" 的正文" }
                Button { text: "保存" }
            }
        }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(
            out,
            r#"VLayout { Button { text: "标签" } Label { text: "含 } 与 \"引号\" 的正文" }
                Button { text: "保存" } }"#
        );
    }

    #[test]
    fn substitutes_anonymous_slot() {
        let fs = MemFs {
            files: [(
                "assets/shell.ui".to_string(),
                r#"VLayout { Include { src: "tabs.ui" } {{slot}} }"#.to_string(),
            ), (
                "assets/tabs.ui".to_string(),
                r#"Button { text: "标签" }"#.to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let content = r#"Include { src: "shell.ui" } {
            Label { text: "正文" }
        }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, r#"VLayout { Button { text: "标签" } Label { text: "正文" } }"#);
    }

    #[test]
    fn slot_content_include_resolves_relative_to_host_dir() {
        let fs = MemFs {
            files: [
                ("assets/host/../shell.ui".to_string(), r#"VLayout { {{slot}} }"#.to_string()),
                ("assets/host/body.ui".to_string(), "Body".to_string()),
            ]
            .into_iter()
            .collect(),
        };
        let content = r#"Include { src: "../shell.ui" } {
            Include { src: "body.ui" }
        }"#;
        let out = expand_includes_with(content, &PathBuf::from("assets/host"), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, "VLayout { Body }");
    }

    #[test]
    fn slots_explicitly_pass_through_nested_includes() {
        let fs = MemFs {
            files: [
                ("assets/shell.ui".to_string(), r#"VLayout { Include { src: "tabs.ui" active: "{{active}}" } }"#.to_string()),
                ("assets/tabs.ui".to_string(), r#"Button { active-value: "{{active}}" }"#.to_string()),
            ]
            .into_iter()
            .collect(),
        };
        let content = r#"Include { src: "shell.ui" active: "critical" }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert_eq!(out, r#"VLayout { Button { active-value: "critical" } }"#);
    }

    #[test]
    fn slot_does_not_leak_into_nested_include() {
        let fs = MemFs {
            files: [
                ("assets/shell.ui".to_string(), r#"VLayout { Include { src: "tabs.ui" } }"#.to_string()),
                ("assets/tabs.ui".to_string(), r#"Button { text: "{{active}}" }"#.to_string()),
            ]
            .into_iter()
            .collect(),
        };
        let content = r#"Include { src: "shell.ui" active: "critical" }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        // 不自动继承：内层 {{active}} 留给 View 运行期绑定
        assert_eq!(out, r#"VLayout { Button { text: "{{active}}" } }"#);
    }

    // ---- 条件占位门禁 ----

    #[test]
    fn conditional_slot_selects_matching_branch() {
        let fs = MemFs {
            files: [(
                "assets/tabs.ui".to_string(),
                r#"HLayout {
                    Button { text: "日志" {{if active == "log"}}font-weight: bold color: #409EFF active: true{{else}}color: #606266{{end}} }
                    Button { text: "危急值" {{if active == "critical"}}font-weight: bold color: #409EFF active: true{{else}}color: #606266{{end}} }
                }"#
                .to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let content = r#"Include { src: "tabs.ui" active: "critical" }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert!(out.contains(r#"Button { text: "日志" color: #606266 }"#), "out: {}", out);
        assert!(
            out.contains(r#"Button { text: "危急值" font-weight: bold color: #409EFF active: true }"#),
            "out: {}",
            out
        );
        crate::tree::tokenizer::validate_layout_structure(&out).unwrap();
    }

    #[test]
    fn conditional_slot_without_else_yields_empty_and_keeps_runtime_binding() {
        let fs = MemFs {
            files: [(
                "assets/tabs.ui".to_string(),
                r#"Button { text: "日志" {{if lock == "yes"}}hidden: {{sub_tabs_locked}}{{end}} }"#
                    .to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let plain = expand_includes_with(
            r#"Include { src: "tabs.ui" active: "log" }"#,
            &base(),
            fs.reader(),
            MemFs::normalizer(),
        )
        .unwrap();
        assert_eq!(plain, r#"Button { text: "日志"  }"#);
        assert!(!plain.contains("{{"), "out: {}", plain);
        crate::tree::tokenizer::validate_layout_structure(&plain).unwrap();

        let locked = expand_includes_with(
            r#"Include { src: "tabs.ui" active: "log" lock: "yes" }"#,
            &base(),
            fs.reader(),
            MemFs::normalizer(),
        )
        .unwrap();
        assert_eq!(locked, r#"Button { text: "日志" hidden: {{sub_tabs_locked}} }"#);
        crate::tree::tokenizer::validate_layout_structure(&locked).unwrap();
    }

    #[test]
    fn conditional_slot_supports_not_equal_and_nesting() {
        let fs = MemFs {
            files: [(
                "assets/tabs.ui".to_string(),
                r#"Button { {{if active != "user"}}{{if lock == "yes"}}hidden: {{sub_tabs_locked}}{{else}}color: #606266{{end}}{{else}}color: #409EFF{{end}} }"#
                    .to_string(),
            )]
            .into_iter()
            .collect(),
        };
        let out = expand_includes_with(
            r#"Include { src: "tabs.ui" active: "user" lock: "yes" }"#,
            &base(),
            fs.reader(),
            MemFs::normalizer(),
        )
        .unwrap();
        assert_eq!(out, r#"Button { color: #409EFF }"#);

        let out2 = expand_includes_with(
            r#"Include { src: "tabs.ui" active: "log" lock: "yes" }"#,
            &base(),
            fs.reader(),
            MemFs::normalizer(),
        )
        .unwrap();
        assert_eq!(out2, r#"Button { hidden: {{sub_tabs_locked}} }"#);
    }

    #[test]
    fn slot_expansion_passes_compile_time_structure_gate() {
        // 与 #[view] 宏相同门禁：展开结果须通过 tokenizer 的花括号/插值结构校验。
        let fs = MemFs {
            files: [
                ("assets/shell.ui".to_string(), r#"VLayout { Include { src: "tabs.ui" active: "{{active}}" } {{slot}} }"#.to_string()),
                ("assets/tabs.ui".to_string(), r#"Button { text: "标签" active-value: "{{active}}" @click: "tab_critical" }"#.to_string()),
            ]
            .into_iter()
            .collect(),
        };
        let content = r#"Include { src: "shell.ui" active: "critical" } {
            Label { text: "{{title}}" }
        }"#;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        crate::tree::tokenizer::validate_layout_structure(&out).unwrap();
        assert!(out.contains(r#"active-value: "critical""#));
        assert!(out.contains(r#"@click: "tab_critical""#));
        assert!(out.contains(r#"Label { text: "{{title}}" }"#), "out: {}", out);
    }

    #[test]
    fn errors_on_unclosed_slot_block() {
        let fs = MemFs { files: HashMap::new() };
        let content = r#"Include { src: "shell.ui" content: { Label { text: "x" }"#;
        let err = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap_err();
        assert!(err.contains("missing closing '}'"), "unexpected: {}", err);
    }

    #[test]
    fn tab_page_src_inlines_view_content_and_tracks_deps() {
        let fs = MemFs {
            files: [
                ("assets/ui/user_manage.ui".to_string(), "VLayout { Label { text: \"用户列表\" } Include { src: \"common/btn.ui\" } }".to_string()),
                ("assets/ui/common/btn.ui".to_string(), "Button { text: \"新增用户\" }".to_string()),
            ].into_iter().collect(),
        };
        let content = r#"Tab {
    active-value: "user"
    TabPage { title: "用户管理" value: "user" src: "ui/user_manage" }
    TabPage { title: "系统设置" value: "sys" }
}"#;
        let mut deps = Vec::new();
        let out = expand_impl(
            content,
            &base(),
            &fs.reader(),
            &MemFs::normalizer(),
            &mut HashSet::new(),
            0,
            &mut Some(&mut deps),
        ).unwrap();
        crate::tree::tokenizer::validate_layout_structure(&out).unwrap();
        assert!(out.contains(r#"title: "用户管理" value: "user""#), "out: {}", out);
        assert!(!out.contains("src: \"ui/user_manage\""), "src 应在内联后移除: {}", out);
        assert!(out.contains(r#"Label { text: "用户列表" }"#), "out: {}", out);
        assert!(out.contains(r#"Button { text: "新增用户" }"#), "嵌套 Include 应递归展开: {}", out);
        assert!(out.contains(r#"TabPage { title: "系统设置" value: "sys" }"#), "无 src 的页不变: {}", out);
        assert_eq!(deps.len(), 2, "应追踪子视图与其内嵌 Include 两个 .ui 文件");
    }

    #[test]
    fn tab_page_src_detects_circular_view() {
        let fs = MemFs {
            files: [("assets/ui/a.ui".to_string(), "TabPage { src: \"ui/a\" }".to_string())]
                .into_iter().collect(),
        };
        let content = r#"Tab { TabPage { title: "A" src: "ui/a" } }"#;
        let err = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap_err();
        assert!(err.contains("Circular tab page view"), "unexpected: {}", err);
    }

    #[test]
    fn include_regex_ignores_comments_strings_and_identifier_suffix() {
        let fs = MemFs {
            files: [("assets/part.ui".to_string(), "Label { text: \"ok\" }".to_string())]
                .into_iter().collect(),
        };
        let content = r##"
            # 示例：Include { src: "missing.ui" }
            // 另一条注释：Include { src: "missing2.ui" }
            MyInclude { src: "part.ui" }
            Label { text: "Include { src: \"in-string.ui\" }" }
            Include { src: "part.ui" }
        "##;
        let out = expand_includes_with(content, &base(), fs.reader(), MemFs::normalizer()).unwrap();
        assert!(out.contains("Label { text: \"ok\" }"), "真实 Include 应展开: {}", out);
        assert!(out.contains("MyInclude { src: \"part.ui\" }"), "非独立标签不得命中");
        assert!(out.contains("# 示例：Include { src: \"missing.ui\" }"), "注释不得展开");
        assert!(out.contains("// 另一条注释：Include { src: \"missing2.ui\" }"), "// 注释不得展开");
        assert!(out.contains("Include { src: \\\"in-string.ui\\\" }"), "字符串内不得展开");
    }
}
