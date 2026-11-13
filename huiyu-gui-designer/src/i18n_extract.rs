//! 待译源串抽取（M36·N1 设计器侧）
//!
//! 目的：把工程内所有 `.ui` 里**承载用户可见文本、却未经 `tr` 包裹**的静态字符串字面量收集成
//! 一份去重清单，供翻译者据此建 `locales/*.toml`，并（可选）产出去重恒等草稿
//! `locales/_source.toml`（key = value，右值待替换为译文）。
//!
//! ## 口径与边界
//! - **源串即 key**（与 [`huiyu_gui_common::i18n`] 一致）：抽取的是 DSL 里**已写死的字面量原文**；
//! - 只取 `AttrValue::String`（双引号字面量），**跳过** `{{...}}` 插值 / 表达式 / 反引号模板
//!   （那些已在 `{{tr(...)}}` 或运行期替换的管辖内，非"待补 tr 的裸字面量"）；
//! - 属性名白名单见 [`TRANSLATABLE_ATTRS`]：按「用户可见文本」语义写死，**不**依赖 catalog 的
//!   `AttrKind`——如 `placeholder` 在 catalog 里归 `Url`，却确是可见文本，故须本清单显式覆盖。
//!
//! ## 可无头单测
//! [`extract_from_files`] 接受 `(路径, 内容)` 对、纯逻辑不碰磁盘（同 `project::IncludeGraph::from_files`
//! 的注入式口径）；真实磁盘遍历由 [`extract_from_root`] 复用 [`project::collect_ui_files`] 完成。

use std::collections::BTreeMap;
use std::path::Path;

use huiyu_gui::huiyu_gui_ui::tree::tokenizer::{parse_layout, AttrValue, Component};

/// 承载用户可见文本、需要翻译的属性名（口径写死，见模块头「口径与边界」）。
///
/// 刻意保守：排除 `id`/`name`/`prop`/`field`/`src`/`icon`/`url` 等标识符与资源键（非散文、不该译）。
pub const TRANSLATABLE_ATTRS: &[&str] = &[
    "text", "label", "title", "placeholder", "message", "content", "description", "tooltip",
    "header", "hint",
];

/// 一条待译记录：源串 + 其在工程中的出现处（`文件路径:Tag#属性`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtractedString {
    /// 去重后的源串原文。
    pub source: String,
    /// 出现处列表（已排序去重），供报告里定位「该串出现在哪些文件的哪个组件」。
    pub locations: Vec<String>,
}

/// 收集单个组件（含其全部后代）命中的待译字面量到 `out`：`(出现处标识, 源串)`。
///
/// `attributes` 是 `HashMap`、迭代序不定，故本函数**不排序**——排序与去重统一交给
/// [`extract_from_files`]（以 `BTreeMap` 按源串归并、处所逐条排序）。
fn collect_component(comp: &Component, file: &str, out: &mut Vec<(String, String)>) {
    for (k, v) in &comp.attributes {
        if !TRANSLATABLE_ATTRS.contains(&k.as_str()) {
            continue;
        }
        // 仅取双引号静态字面量；插值/表达式/模板已被 tr 或运行期替换管辖，不当作"待补"。
        if let AttrValue::String(s) = v {
            if s.is_empty() {
                continue;
            }
            out.push((format!("{file}:{}#{k}", comp.tag), s.clone()));
        }
    }
    for child in &comp.children {
        collect_component(child, file, out);
    }
}

/// 由 `(路径, 内容)` 对抽取**去重、按源串排序**的待译清单（纯逻辑、无 fs，供单测与磁盘扫描共用）。
///
/// 内容非 `.ui` 或解析为空时静默贡献零条；坏语法由 `parse_layout` 内部容错（不 panic）。
pub fn extract_from_files(files: &[(String, String)]) -> Vec<ExtractedString> {
    // BTreeMap 保证源串字典序（跨平台稳定输出，与 IncludeGraph「去重、字典序」同口径）。
    let mut acc: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (path, content) in files {
        for comp in parse_layout(content) {
            let mut hits = Vec::new();
            collect_component(&comp, path, &mut hits);
            for (loc, src) in hits {
                acc.entry(src).or_default().push(loc);
            }
        }
    }
    acc.into_iter()
        .map(|(source, mut locations)| {
            locations.sort();
            locations.dedup();
            ExtractedString { source, locations }
        })
        .collect()
}

/// 从磁盘递归 `root` 下全部 `.ui` 并抽取待译清单（fs 侧；纯逻辑在 [`extract_from_files`]）。
pub fn extract_from_root(root: &Path) -> Vec<ExtractedString> {
    let mut paths = Vec::new();
    crate::project::collect_ui_files(root, 0, &mut paths);
    let files: Vec<(String, String)> = paths
        .into_iter()
        .map(|p| {
            let content = huiyu_gui::common::util::file_util::read_text_file(&p);
            (p, content)
        })
        .collect();
    extract_from_files(&files)
}

/// 把待译清单渲染为可读报告文本（进设计器「编译输出」页签；每条源串一行、附出现处计数与样例）。
pub fn render_report(list: &[ExtractedString]) -> String {
    let mut s = String::new();
    for (i, item) in list.iter().enumerate() {
        s.push_str(&format!(
            "[{}] \"{}\"  ← {} 处（{}）\n",
            i + 1,
            item.source,
            item.locations.len(),
            item.locations.first().map(|x| x.as_str()).unwrap_or("-")
        ));
    }
    s
}

/// 渲染 `locales/_source.toml` **恒等草稿**文本（`"源串" = "源串"`，右值待翻译者替换为目标语言）。
///
/// 引号转义与 [`huiyu_gui_common::i18n`] 的 `scan_quoted` 对应（`\\` 与 `\"`）；如此产出的草稿可被
/// `load_locale` 原样解析（除右值外的骨架合法）。
pub fn render_source_draft(list: &[ExtractedString]) -> String {
    let mut s = String::from(
        "# 自动抽取的待译源串清单（恒等草稿）\n\
         # 请把每行右值替换为目标语言译文，另存为 locales/<lang>.toml。\n",
    );
    for item in list {
        let esc = escape_dsl_quotes(&item.source);
        s.push_str(&format!("\"{esc}\" = \"{esc}\"\n"));
    }
    s
}

/// 为 flat-TOML 引号串转义：反斜杠先行、再双引号（与 i18n catalog 解析器可逆）。
fn escape_dsl_quotes(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for c in src.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 判据「抽取清单去重 + 覆盖 text/label」：同一源串跨文件/跨属性只出一次，
    /// `text`/`label`/`placeholder` 均被收，`id`/`name`/裸标识符/颜色/插值均不入围。
    #[test]
    fn extract_dedups_and_covers_text_label_placeholder() {
        let files = vec![
            (
                "a/a.ui".to_string(),
                "VLayout {\n    Label { text: \"确定\" }\n    Button { text: \"提交\" label: \"确定\" id: \"btn1\" }\n}".to_string(),
            ),
            (
                "b/b.ui".to_string(),
                "Form { Input { placeholder: \"请输入\" text: \"确定\" width: 100px } }".to_string(),
            ),
        ];
        let list = extract_from_files(&files);
        // 去重后唯一源串：确定 / 提交 / 请输入（"确定" 跨 3 处仍只 1 条）。
        let mut sources: Vec<&str> = list.iter().map(|e| e.source.as_str()).collect();
        sources.sort_unstable();
        let mut expected = vec!["提交", "确定", "请输入"];
        expected.sort_unstable();
        assert_eq!(sources, expected, "应按源串去重（序由 BTreeMap 保证，此处不钉中文具体序）：{list:?}");
        // "确定" 记录 3 个出现处（a.ui Label#text、a.ui Button#label、b.ui Input#text），已排序去重。
        let ok = list.iter().find(|e| e.source == "确定").unwrap();
        assert_eq!(ok.locations.len(), 3, "确定应汇总 3 处出现：{:?}", ok.locations);
        // placeholder 虽属 catalog Url 类，仍被收（白名单口径钉死）。
        assert!(list.iter().any(|e| e.source == "请输入"));
        // id/name/裸标识符值（如 Form、Input tag、width 数值、orientation 裸串）不进清单：
        // 尤其 `id: "btn1"` 不得出现。
        assert!(!list.iter().any(|e| e.source == "btn1"), "id 字面量不得被抽取");
    }

    /// 跳过插值 / 表达式 / 反引号模板：那些不是"待补 tr 的裸字面量"。
    #[test]
    fn skips_interpolation_and_template_values() {
        let files = vec![(
            "c.ui".to_string(),
            "Label { text: {{status}} title: `你好 {{n}}` content: \"真字面量\" }".to_string(),
        )];
        let list = extract_from_files(&files);
        let sources: Vec<&str> = list.iter().map(|e| e.source.as_str()).collect();
        // 仅双引号静态字面量被收；插值与模板被跳过。
        assert_eq!(sources, vec!["真字面量"], "只应抽到静态字面量：{list:?}");
    }

    /// 草稿可被 common i18n 的 catalog 解析器原样读回（反斜杠转义闭环、恒等骨架合法）。
    ///
    /// 源串取 `a\b`（含一个反斜杠）：DSL 双引号串以 `[^"]*` 匹配、反斜杠按字面保留，
    /// 故该串是 `.ui` 里可真实出现的字面量；而 `"` 本身无法进 DSL 串，不作测试。
    #[test]
    fn source_draft_roundtrips_through_catalog_parser() {
        let files = vec![(
            "d.ui".to_string(),
            "Button { text: \"a\\b\" }".to_string(),
        )];
        let list = extract_from_files(&files);
        assert_eq!(list.len(), 1, "应抽到唯一源串：{list:?}");
        assert_eq!(list[0].source, "a\\b", "源串应保留单个反斜杠：{:?}", list[0].source);
        let draft = render_source_draft(&list);
        let parsed = huiyu_gui::common::i18n::parse_catalog(&draft);
        // 草稿里的每条源串都应能解回，且 value == key（恒等）。
        for item in &list {
            assert_eq!(
                parsed.get(&item.source).map(|s| s.as_str()),
                Some(item.source.as_str()),
                "草稿恒等条目应可解析回：{:?}",
                item.source
            );
        }
    }

    /// 报告文本含条数与出现处，供「编译输出」页签可读呈现。
    #[test]
    fn report_lists_every_source_with_location() {
        let files = vec![(
            "e.ui".to_string(),
            "Label { text: \"保存\" }".to_string(),
        )];
        let list = extract_from_files(&files);
        let report = render_report(&list);
        assert!(report.contains("保存"), "报告应含源串：{report}");
        assert!(report.contains("1 处"), "报告应含出现处计数：{report}");
    }
}
