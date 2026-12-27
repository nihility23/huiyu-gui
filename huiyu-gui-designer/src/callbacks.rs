//! UI 事件绑定 ↔ Rust 回调实现的双向关联解析（纯逻辑，可无头单测）。
//!
//! 单一权威源：
//! - `.ui` 文本中的 `@event: "handler"` 是「界面 → 代码」的绑定声明；
//! - 工程 `src/**/*.rs` 中的 `#[callback] async fn handler(...)` 是真正回调实现。
//!
//! 本模块只做文本级定位（行号 + 文件路径），不重建 CST、不触碰全局态：
//! - [`parse_ui_bindings`] 逐行解析事件绑定并追踪最近外层组件标签/`id`；
//! - [`scan_rust_callbacks`] 扫描 Rust 源码收集 `#[callback]` / `fn` 定义；
//! - [`resolve_bindings`] 按回调名关联两侧，产出 [`CallbackRow`] 供设计器「事件 / 回调」面板展示；
//! - [`symbol_at`] / [`quoted_handler_at_line`] 支撑编辑器 F12「转到回调实现 / 转到 UI 绑定」。

use std::path::{Path, PathBuf};

use huiyu_gui::huiyu_gui_macros::FieldAccessor;

/// `.ui` 文件中的一条事件绑定（行号为 1 基）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiBinding {
    /// 事件名，如 `click` / `breakpoint` / `globalkeydown`
    pub event: String,
    /// 回调函数名，如 `on_start_debug`
    pub handler: String,
    /// `.ui` 中的 1 基行号
    pub line: usize,
    /// 最近外层组件标签，如 `Button`
    pub tag: String,
    /// 该组件的 `id` 属性（若有）
    pub widget_id: String,
}

/// Rust 源码中的一个函数定义（行号为 1 基）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RustFn {
    /// 函数名
    pub name: String,
    /// 规范化的 `/` 分隔绝对路径
    pub file: String,
    /// 函数定义所在的 1 基行号
    pub line: usize,
    /// 是否带 `#[callback]` 标注（优先于同名普通函数）
    pub is_callback: bool,
}

/// 已关联的绑定：`.ui` 侧 + 可选的 Rust 实现。
#[derive(Clone, Debug)]
pub struct ResolvedBinding {
    pub binding: UiBinding,
    pub def: Option<RustFn>,
}

/// 「事件 / 回调」面板的行模型（`Tree` 显示 `$name`，`#[key] id` 携跳转定位串）。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct CallbackRow {
    /// 跳转键：`"{ui_line}|{rust_file}:{rust_line}"`（未实现时后半为空）
    #[key]
    pub id: String,
    /// 展示文本：`"✓ @click on_run → main.rs:42"` / `"○ @click on_x（未实现）"`
    pub name: String,
    /// 组件上下文，如 `Button#run_btn`
    pub section: String,
}

/// 判断标识符字符（ASCII，DSL 事件名/回调名/Rust 函数名均为此集合）。
fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// 单行内按源码顺序发生的事件（字节偏移 + 语义），用于精确追踪同行标签/id/绑定。
#[derive(Clone, Debug)]
enum LineEvent {
    Open(String),
    Close,
    Id(String),
    Bind(String, String),
}

/// 扫描一行中 `@event: "handler"` 形式的全部绑定（携带字节偏移）。
fn scan_bindings_in_line(line: &str, out: &mut Vec<(usize, String, String)>) {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'@' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < bytes.len() && (is_ident_char(bytes[j] as char) || bytes[j] == b'-') {
            j += 1;
        }
        let event = &line[i + 1..j];
        if event.is_empty() || event.starts_with('-') {
            i += 1;
            continue;
        }
        let mut k = j;
        while k < bytes.len() && bytes[k].is_ascii_whitespace() {
            k += 1;
        }
        if k >= bytes.len() || bytes[k] != b':' {
            i = j.max(i + 1);
            continue;
        }
        k += 1;
        while k < bytes.len() && bytes[k].is_ascii_whitespace() {
            k += 1;
        }
        if k >= bytes.len() || bytes[k] != b'"' {
            i = k.max(i + 1);
            continue;
        }
        let start = k + 1;
        let mut end = start;
        while end < bytes.len() && bytes[end] != b'"' {
            end += 1;
        }
        if end < bytes.len() && !line[start..end].contains("{{") {
            out.push((i, event.to_string(), line[start..end].trim().to_string()));
        }
        i = (end + 1).max(i + 1);
    }
}

/// 将字符串字面量内容替换为等长空格（保持 UTF-8 字节偏移与原文一致），
/// 便于扫描花括号与标签而不被字符串中的 `{}` 干扰。
fn blank_strings(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_str = false;
    for c in line.chars() {
        match c {
            '"' => {
                in_str = !in_str;
                out.push('"');
            }
            _ if in_str => {
                for _ in 0..c.len_utf8() {
                    out.push(' ');
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// 取 `{` 前紧邻的标识符（用于识别组件标签 `Button {`；允许标签与 `{` 间有空白）。
fn ident_before(s: &str, pos: usize) -> Option<&str> {
    let prefix = &s[..pos];
    let mut end = pos;
    while end > 0 && prefix.as_bytes()[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && is_ident_char(prefix.as_bytes()[start - 1] as char) {
        start -= 1;
    }
    if start == end {
        return None;
    }
    let word = &prefix[start..end];
    word.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_').then_some(word)
}

/// 解析 `.ui` 源文本中的全部事件绑定，同时精确追踪最近外层组件标签与 `id`
/// （含 `Code { @breakpoint: "..." }` 这类标签与绑定同行的写法）。
pub fn parse_ui_bindings(src: &str) -> Vec<UiBinding> {
    let mut out = Vec::new();
    let mut stack: Vec<(String, String)> = Vec::new();
    for (idx, raw) in src.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim_start();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }
        let stripped = blank_strings(raw);
        let mut events: Vec<(usize, LineEvent)> = Vec::new();
        // 花括号与标签：遇 `{` 入栈（前一标识符形如标签则记名），遇 `}` 出栈。
        for (byte_i, ch) in stripped.char_indices() {
            match ch {
                '{' => {
                    let name = ident_before(&stripped, byte_i)
                        .filter(|w| w.chars().next().is_some_and(|c| c.is_ascii_uppercase()))
                        .unwrap_or("")
                        .to_string();
                    events.push((byte_i, LineEvent::Open(name)));
                }
                '}' => events.push((byte_i, LineEvent::Close)),
                _ => {}
            }
        }
        // `id:` 属性：要求前有非标识符边界，避免把 `grid:` / `valid:` 误当作 id。
        let mut search_from = 0;
        while let Some(rel) = stripped[search_from..].find("id:") {
            let eq = search_from + rel;
            let boundary_ok = eq == 0 || !is_ident_char(stripped.as_bytes()[eq - 1] as char);
            search_from = eq + 3;
            if !boundary_ok {
                continue;
            }
            let after = &raw[eq + 3..];
            if let Some(q0) = after.find('"') {
                let rest = &after[q0 + 1..];
                if let Some(q1) = rest.find('"') {
                    events.push((eq, LineEvent::Id(rest[..q1].to_string())));
                }
            }
            break;
        }
        let mut raw_bindings = Vec::new();
        scan_bindings_in_line(raw, &mut raw_bindings);
        for (pos, event, handler) in raw_bindings {
            events.push((pos, LineEvent::Bind(event, handler)));
        }
        events.sort_by_key(|(pos, _)| *pos);
        for (_, ev) in events {
            match ev {
                LineEvent::Open(tag) => stack.push((tag, String::new())),
                LineEvent::Close => { stack.pop(); }
                LineEvent::Id(id) => {
                    if let Some(top) = stack.last_mut() {
                        top.1 = id;
                    }
                }
                LineEvent::Bind(event, handler) => {
                    let (tag, widget_id) = stack.last().cloned().unwrap_or_default();
                    out.push(UiBinding { event, handler, line: line_no, tag, widget_id });
                }
            }
        }
    }
    out
}

/// 递归扫描 Rust 源文件（`.rs`）；跳过 `target` / `.git` / `node_modules`。
fn collect_rs_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 6 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for ent in entries.flatten() {
        let path = ent.path();
        let name = ent.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if matches!(name.as_str(), "target" | ".git" | "node_modules" | ".idea") {
                continue;
            }
            collect_rs_files(&path, depth + 1, out);
        } else if name.ends_with(".rs") {
            out.push(path);
        }
    }
}

/// 从单行中提取 `fn <name>` 的函数名（忽略 `//` 行注释）。
fn fn_name_in_line(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    if trimmed.starts_with("//") {
        return None;
    }
    let bytes = line.as_bytes();
    let mut i = 0;
    while i + 2 < bytes.len() {
        if bytes[i] == b'f' && bytes[i + 1] == b'n' && bytes[i + 2].is_ascii_whitespace() {
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            let start = j;
            while j < bytes.len() && is_ident_char(bytes[j] as char) {
                j += 1;
            }
            if j > start {
                return Some(line[start..j].to_string());
            }
        }
        i += 1;
    }
    None
}

/// 扫描工程目录下的 Rust 回调定义：优先 `<root>/src`，否则扫描 `<root>` 本身。
pub fn scan_rust_callbacks(root: &Path) -> Vec<RustFn> {
    let mut files = Vec::new();
    let src_dir = root.join("src");
    if src_dir.is_dir() {
        collect_rs_files(&src_dir, 0, &mut files);
    } else if root.is_dir() {
        collect_rs_files(root, 0, &mut files);
    }
    files.sort();
    let mut out = Vec::new();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let file = path.to_string_lossy().replace('\\', "/");
        let mut pending_callback = false;
        for (idx, line) in text.lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with("#[callback") {
                pending_callback = true;
                continue;
            }
            if let Some(name) = fn_name_in_line(line) {
                out.push(RustFn {
                    name,
                    file: file.clone(),
                    line: idx + 1,
                    is_callback: pending_callback,
                });
                pending_callback = false;
            }
        }
    }
    out
}

/// Rust 定义扫描缓存：同一工程根只扫一次，显式「重新扫描」或切换工程时刷新。
static DEF_CACHE: std::sync::Mutex<Option<(String, Vec<RustFn>)>> = std::sync::Mutex::new(None);

/// 取工程根下的 Rust 回调定义（带根路径缓存；`force = true` 强制重扫）。
pub fn cached_rust_defs(root: &Path, force: bool) -> Vec<RustFn> {
    let key = root.to_string_lossy().replace('\\', "/").to_lowercase();
    if !force {
        if let Ok(g) = DEF_CACHE.lock() {
            if let Some((cached_key, defs)) = g.as_ref() {
                if *cached_key == key {
                    return defs.clone();
                }
            }
        }
    }
    let defs = scan_rust_callbacks(root);
    if let Ok(mut g) = DEF_CACHE.lock() {
        *g = Some((key, defs.clone()));
    }
    defs
}

/// 清除扫描缓存（切换工程根时调用）。
pub fn clear_def_cache() {
    if let Ok(mut g) = DEF_CACHE.lock() {
        *g = None;
    }
}

/// 按函数名建立索引：`#[callback]` 标注的定义优先，其次按路径字典序取首个。
pub fn index_defs(defs: &[RustFn]) -> std::collections::HashMap<String, RustFn> {
    let mut map = std::collections::HashMap::new();
    for d in defs {
        match map.get(&d.name) {
            None => { map.insert(d.name.clone(), d.clone()); }
            Some(prev) if d.is_callback && !prev.is_callback => {
                map.insert(d.name.clone(), d.clone());
            }
            _ => {}
        }
    }
    map
}

/// 把 `.ui` 绑定与 Rust 回调定义关联起来。
pub fn resolve_bindings(bindings: &[UiBinding], defs: &[RustFn]) -> Vec<ResolvedBinding> {
    let idx = index_defs(defs);
    bindings.iter().map(|b| ResolvedBinding {
        binding: b.clone(),
        def: idx.get(&b.handler).cloned(),
    }).collect()
}

/// 生成「事件 / 回调」面板的行模型；已解析的回调排在前面，未实现的置后便于补齐。
pub fn callback_rows(resolved: &[ResolvedBinding]) -> Vec<CallbackRow> {
    let mut rows: Vec<CallbackRow> = resolved.iter().map(|r| {
        let b = &r.binding;
        let (icon, target) = match &r.def {
            Some(d) => ("✓", format!("{}:{}", Path::new(&d.file).file_name()
                .map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| d.file.clone()), d.line)),
            None => ("○", "未找到实现".to_string()),
        };
        let rust_part = r.def.as_ref()
            .map(|d| format!("{}:{}", d.file, d.line))
            .unwrap_or_default();
        let ctx = if b.widget_id.is_empty() { b.tag.clone() } else { format!("{}#{}", b.tag, b.widget_id) };
        CallbackRow {
            id: format!("{}|{}", b.line, rust_part),
            name: format!("{icon} @{} {} → {target}", b.event, b.handler),
            section: ctx,
        }
    }).collect();
    rows.sort_by_key(|r| (r.name.starts_with('○'), r.id.clone()));
    rows
}

/// 在 `.ui` 源文本中查找某回调的全部绑定行（1 基），用于从 Rust 实现反查 UI 绑定。
pub fn ui_lines_for_handler(ui_src: &str, handler: &str) -> Vec<(usize, UiBinding)> {
    parse_ui_bindings(ui_src)
        .into_iter()
        .filter(|b| b.handler == handler)
        .map(|b| (b.line, b))
        .collect()
}

/// 取光标所在位置（0 基行/字符列）的标识符；用于 F12 关联跳转。
pub fn symbol_at(src: &str, line0: usize, col0: usize) -> Option<String> {
    let line = src.lines().nth(line0)?;
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let col = col0.min(chars.len());
    let mut anchor = if col < chars.len() { col } else { col.saturating_sub(1) };
    if !is_ident_char(chars[anchor]) {
        // 光标落在引号/空格上：向左找最近的标识符
        while anchor > 0 && !is_ident_char(chars[anchor]) {
            anchor -= 1;
        }
        if !is_ident_char(chars[anchor]) {
            return None;
        }
    }
    let mut s = anchor;
    while s > 0 && is_ident_char(chars[s - 1]) {
        s -= 1;
    }
    let mut e = anchor + 1;
    while e < chars.len() && is_ident_char(chars[e]) {
        e += 1;
    }
    let word: String = chars[s..e].iter().collect();
    (!word.chars().next().is_some_and(|c| c.is_ascii_digit())).then_some(word)
}

/// 在光标所在行及其上方数行内查找 Rust 函数定义，返回 `(函数名, 1 基定义行)`；
/// 用于从 `#[callback]` 实现反查 `.ui` 绑定。
pub fn rust_fn_near_line(src: &str, line0: usize) -> Option<(String, usize)> {
    let lines: Vec<&str> = src.lines().collect();
    for l in (line0.saturating_sub(3)..=line0.min(lines.len().saturating_sub(1))).rev() {
        if let Some(name) = fn_name_in_line(lines[l]) {
            return Some((name, l + 1));
        }
    }
    None
}

/// 若 0 基行上是 `@event: "handler"`，直接返回该 `handler`（无需光标精确落在标识符上）。
pub fn quoted_handler_at_line(src: &str, line0: usize) -> Option<String> {
    let line = src.lines().nth(line0)?;
    parse_ui_bindings(line)
        .into_iter()
        .find(|b| b.line == 1)
        .map(|b| b.handler)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ui_bindings_tracks_component_and_ignores_comments() {
        let src = r#"
# 注释里的 @click: "not_a_handler" 不应被解析
Window {
    VLayout {
        Button {
            id: "run_btn"
            text: "运行"
            @click: "on_run" @cursorchange: "on_cursor"
        }
        Code { @breakpoint: "on_bp" }
    }
}
"#;
        let bs = parse_ui_bindings(src);
        assert_eq!(bs.len(), 3, "应解析出 3 条绑定: {bs:?}");
        assert_eq!(bs[0].event, "click");
        assert_eq!(bs[0].handler, "on_run");
        assert_eq!(bs[0].tag, "Button");
        assert_eq!(bs[0].widget_id, "run_btn");
        assert_eq!(bs[1].handler, "on_cursor");
        assert_eq!(bs[2].event, "breakpoint");
        assert_eq!(bs[2].handler, "on_bp");
        assert_eq!(bs[2].tag, "Code");
    }

    #[test]
    fn resolve_prefers_callback_attr_and_marks_missing() {
        let bs = parse_ui_bindings("Button { @click: \"on_run\" }\nButton { @click: \"on_missing\" }\n");
        let defs = vec![
            RustFn { name: "on_run".into(), file: "C:/p/src/plain.rs".into(), line: 10, is_callback: false },
            RustFn { name: "on_run".into(), file: "C:/p/src/view.rs".into(), line: 42, is_callback: true },
        ];
        let rows = callback_rows(&resolve_bindings(&bs, &defs));
        assert_eq!(rows.len(), 2);
        assert!(rows[0].id.ends_with("C:/p/src/view.rs:42"), "应优先 #[callback]: {}", rows[0].id);
        assert!(rows[0].name.contains("✓") && rows[0].name.contains("view.rs:42"), "{}", rows[0].name);
        assert!(rows[1].name.contains("未找到实现"), "{}", rows[1].name);
    }

    #[test]
    fn symbol_and_quoted_handler_support_f12() {
        let src = "        @click: \"on_start_debug\"\n";
        assert_eq!(symbol_at(src, 0, 20), Some("on_start_debug".into()));
        assert_eq!(quoted_handler_at_line(src, 0), Some("on_start_debug".into()));
        assert_eq!(quoted_handler_at_line("Label { text: \"hi\" }", 0), None);
        let inline = "        Button { text: \"刷新数据\" width: 120px height: 36px background-color: #3C7E9E color: #F5F8FA @click: \"on_refresh\" }";
        assert_eq!(quoted_handler_at_line(inline, 0), Some("on_refresh".into()));
    }

    #[test]
    fn ui_lines_for_handler_finds_binding_line() {
        let src = "Window {\n    Button { @click: \"on_run\" }\n}\n";
        let hits = ui_lines_for_handler(src, "on_run");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].0, 2);
    }
}
