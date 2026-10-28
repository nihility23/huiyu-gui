//! M9·C2 ViewModel 骨架生成。
//!
//! 从 `.ui` 的 [A1 无损 CST](super::ast) 反推 [ViewModelScaffold]：
//! - **字段**：所有 `{{field}}` 整值插值、反引号模板内含的 `{{field}}`、`$field` 约定；
//! - **回调**：`on-<event>` 绑定属性的值（字符串/标识符，去引号与前导 `@`）。
//!
//! 生成骨架 Rust 文本（供新建文件），以及 [MergeReport]（供编辑既有文件——**冲突只提示不覆盖**，
//! 仅列出真正缺失、需追加的字段/回调）。产物为纯文本，可完整无头验证。
//!
//! 字段类型此处统一 `String` 占位；精确类型/枚举域推断归属性面板（B3）按需补充，不在此虚构。

use std::collections::BTreeSet;

use super::ast::{Item, Tok, TokKind, UiDocument, UiNode};

/// 收集节点子树内全部 token（含属性、伪类块、子节点，递归）。
fn collect_toks<'a>(node: &'a UiNode, out: &mut Vec<&'a Tok>) {
    out.push(&node.tag);
    if let Some(o) = &node.open {
        out.push(o);
    }
    for it in &node.items {
        collect_item_toks(it, out);
    }
    if let Some(c) = &node.close {
        out.push(c);
    }
}

fn collect_item_toks<'a>(it: &'a Item, out: &mut Vec<&'a Tok>) {
    match it {
        Item::Attr(a) => {
            out.push(&a.key);
            if let Some(c) = &a.colon {
                out.push(c);
            }
            for v in &a.value {
                out.push(v);
            }
        }
        Item::Pseudo(p) => {
            out.push(&p.colon);
            out.push(&p.name);
            out.push(&p.open);
            for sub in &p.items {
                collect_item_toks(sub, out);
            }
            out.push(&p.close);
        }
        Item::Child(c) => collect_toks(c, out),
    }
}

/// 从一段文本（插值/模板原文）中提取全部 `{{ field }}` 内的起始标识符。
fn fields_in_braces(text: &str, out: &mut BTreeSet<String>) {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b'{' && bytes[i + 1] == b'{' {
            let start = i + 2;
            let mut j = start;
            while j + 1 < bytes.len() && !(bytes[j] == b'}' && bytes[j + 1] == b'}') {
                j += 1;
            }
            let inner = text[start..j].trim();
            if let Some(id) = leading_ident(inner) {
                out.insert(id);
            }
            i = j + 2;
        } else {
            i += 1;
        }
    }
}

/// 取字符串起始标识符（`[A-Za-z_][A-Za-z0-9_]*`）。
fn leading_ident(s: &str) -> Option<String> {
    let mut it = s.chars();
    let first = it.next()?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    let mut acc = String::new();
    acc.push(first);
    for c in it {
        if c.is_ascii_alphanumeric() || c == '_' {
            acc.push(c);
        } else {
            break;
        }
    }
    Some(acc)
}

/// 生成的视图模型骨架（字段 + 回调）。
#[derive(Debug, Clone, Default)]
pub struct ViewModelScaffold {
    /// 结构体名（由调用方指定）。
    pub struct_name: String,
    /// UI 名（get_ui_name / include_str 基名）。
    pub ui_name: String,
    /// 绑定字段（升序去重）。
    pub fields: Vec<String>,
    /// 回调方法名（升序去重）。
    pub callbacks: Vec<String>,
}

impl ViewModelScaffold {
    /// 从 `.ui` 源文本抽取骨架。`struct_name`/`ui_name` 由调用方传入。
    pub fn extract(src: &str, struct_name: &str, ui_name: &str) -> ViewModelScaffold {
        let doc = UiDocument::parse(src);
        let mut toks: Vec<&Tok> = Vec::new();
        for r in &doc.roots {
            collect_toks(r, &mut toks);
        }
        let mut fields: BTreeSet<String> = BTreeSet::new();
        let mut callbacks: BTreeSet<String> = BTreeSet::new();

        // {{field}} 与模板内含 {{field}}
        for t in &toks {
            match t.kind {
                TokKind::Interp => fields_in_braces(&t.text, &mut fields),
                TokKind::Template => fields_in_braces(&t.text, &mut fields),
                TokKind::Word => {
                    // $field 约定
                    if let Some(rest) = t.text.strip_prefix('$') {
                        if let Some(id) = leading_ident(rest) {
                            fields.insert(id);
                        }
                    }
                }
                _ => {}
            }
        }

        // on-<event> 回调：遍历所有 Attr，key 以 "on-" 起始者，取 value 首个非空白 token 文本
        for r in &doc.roots {
            gather_callbacks(r, &mut callbacks);
        }

        ViewModelScaffold {
            struct_name: struct_name.to_string(),
            ui_name: ui_name.to_string(),
            fields: fields.into_iter().collect(),
            callbacks: callbacks.into_iter().collect(),
        }
    }

    /// 渲染为骨架 Rust 文本（新建文件用）。
    pub fn render(&self) -> String {
        let mut s = String::new();
        s.push_str("// 由设计器生成的 ViewModel 骨架（字段 + 回调桩）。\n");
        s.push_str("#[derive(ViewModel, Default)]\n");
        s.push_str(&format!("pub struct {} {{\n", self.struct_name));
        for f in &self.fields {
            s.push_str(&format!("    pub {}: String,\n", f));
        }
        s.push_str("}\n\n");
        s.push_str(&format!("impl {} {{\n    pub fn new() -> Self {{ Self::default() }}\n}}\n\n", self.struct_name));
        s.push_str("#[view_impl]\n");
        s.push_str(&format!("impl {} for ViewTrait {{\n", self.struct_name));
        s.push_str(&format!("    fn get_ui_name() -> &'static str {{ \"{}\" }}\n", self.ui_name));
        s.push_str(&format!(
            "    fn get_ui_content() -> &'static str {{ include_str!(\"../assets/ui/{}.ui\") }}\n",
            self.ui_name
        ));
        for cb in &self.callbacks {
            s.push_str(&format!("    fn {}(&mut self) {{\n        todo!();\n    }}\n", cb));
        }
        s.push_str("}\n");
        s
    }
}

fn gather_callbacks(node: &UiNode, out: &mut BTreeSet<String>) {
    for it in &node.items {
        match it {
            Item::Attr(a) => {
                if a.name().starts_with("on-") {
                    if let Some(v) = a.value.first() {
                        let name = v.text.trim().trim_matches('"').trim_matches('\'').trim_start_matches('@').to_string();
                        if !name.is_empty() && leading_ident(&name).is_some() {
                            out.insert(name);
                        }
                    }
                }
            }
            Item::Pseudo(p) => {
                for sub in &p.items {
                    if let Item::Attr(a) = sub {
                        if a.name().starts_with("on-") {
                            if let Some(v) = a.value.first() {
                                let name = v.text.trim().trim_matches('"').trim_matches('\'').trim_start_matches('@').to_string();
                                if !name.is_empty() && leading_ident(&name).is_some() {
                                    out.insert(name);
                                }
                            }
                        }
                    }
                }
            }
            Item::Child(c) => gather_callbacks(c, out),
        }
    }
}

/// merge 报告：既有文件与骨架的差异（只提示不覆盖）。
#[derive(Debug, Clone, Default)]
pub struct MergeReport {
    /// 骨架有、既有文件缺 → 需追加的字段。
    pub missing_fields: Vec<String>,
    /// 骨架有、既有文件缺 → 需追加的回调。
    pub missing_callbacks: Vec<String>,
    /// 既有文件已含（冲突）→ 仅提示，不覆盖。
    pub conflicts: Vec<String>,
}

impl ViewModelScaffold {
    /// 对比既有 `.rs` 源文本：字段以 `pub <f> :`、回调以 `fn <cb>(` 判定是否存在。
    pub fn merge_against(&self, existing_rs: &str) -> MergeReport {
        let mut report = MergeReport::default();
        for f in &self.fields {
            let needle = format!("{}:", f);
            let present = existing_rs.contains(&format!("pub {}", needle))
                || existing_rs.contains(&needle);
            if present {
                report.conflicts.push(f.clone());
            } else {
                report.missing_fields.push(f.clone());
            }
        }
        for cb in &self.callbacks {
            let present = existing_rs.contains(&format!("fn {}(", cb));
            if present {
                report.conflicts.push(cb.clone());
            } else {
                report.missing_callbacks.push(cb.clone());
            }
        }
        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_UI: &str = "\
VLayout {
    Label { text: `你好 {{name}}` }
    Input {
        value: {{username}}
        placeholder: \"\"
        on-click: \"@submit\"
        on-change: \"@on_change\"
    }
    List {
        data: {{items}}
        bind: $count
    }
}
";

    #[test]
    fn extract_fields_and_callbacks() {
        let s = ViewModelScaffold::extract(SAMPLE_UI, "DemoView", "demo");
        assert!(s.fields.contains(&"name".to_string()), "{:?}", s.fields);
        assert!(s.fields.contains(&"username".to_string()), "{:?}", s.fields);
        assert!(s.fields.contains(&"items".to_string()), "{:?}", s.fields);
        assert!(s.fields.contains(&"count".to_string()), "$count: {:?}", s.fields);
        assert!(s.callbacks.contains(&"submit".to_string()), "{:?}", s.callbacks);
        assert!(s.callbacks.contains(&"on_change".to_string()), "{:?}", s.callbacks);
    }

    #[test]
    fn render_contains_all() {
        let s = ViewModelScaffold::extract(SAMPLE_UI, "DemoView", "demo");
        let r = s.render();
        assert!(r.contains("pub struct DemoView"), "{r}");
        assert!(r.contains("pub name: String,"), "{r}");
        assert!(r.contains("fn submit(&mut self)"), "{r}");
        assert!(r.contains("fn on_change(&mut self)"), "{r}");
        assert!(r.contains("get_ui_name"), "{r}");
    }

    #[test]
    fn merge_detects_conflict_and_missing() {
        let s = ViewModelScaffold::extract(SAMPLE_UI, "DemoView", "demo");
        // 既有文件已含 name 字段与 submit 回调，缺 username/on_change 等。
        let existing = "pub struct DemoView { pub name: String, } impl DemoView { fn submit(&mut self) {} }";
        let rep = s.merge_against(existing);
        assert!(rep.conflicts.contains(&"name".to_string()), "{:?}", rep.conflicts);
        assert!(rep.conflicts.contains(&"submit".to_string()), "{:?}", rep.conflicts);
        assert!(rep.missing_fields.contains(&"username".to_string()), "{:?}", rep.missing_fields);
        assert!(rep.missing_callbacks.contains(&"on_change".to_string()), "{:?}", rep.missing_callbacks);
        // 不覆盖：既有项绝不进 missing。
        assert!(!rep.missing_fields.contains(&"name".to_string()));
        assert!(!rep.missing_callbacks.contains(&"submit".to_string()));
    }

    #[test]
    fn empty_ui_yields_empty_scaffold() {
        let s = ViewModelScaffold::extract("Box { width: 10px }", "V", "v");
        assert!(s.fields.is_empty(), "{:?}", s.fields);
        assert!(s.callbacks.is_empty(), "{:?}", s.callbacks);
    }
}
