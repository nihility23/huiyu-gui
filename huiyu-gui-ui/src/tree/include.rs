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
//! ```
//! `src` 路径【相对于当前 .ui 文件所在目录】解析（类似 C 的 `#include`），
//! 支持递归展开被引用文件内的 `Include`，并以规范化路径集防止循环引用，
//! 同时设有递归深度上限作为兜底保护。

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use regex::Regex;

/// 递归展开深度上限，作为循环/失控保护的兜底。
const MAX_INCLUDE_DEPTH: u32 = 32;

/// 匹配 `Include` 标签块起始（`Include` + 空白 + 左花括号 `{`）的正则。
///
/// `caps.end()` 即 `{` 之后的位置，块体从该位置起通过花括号配平截取。
fn include_block_regex() -> Regex {
    // `Include` 后允许空白，紧跟 `{`
    Regex::new(r"(?xi) Include \s* \{").expect("valid include regex")
}

/// 匹配 `键 : "路径"` 形式的捕获组（键为 src/file/path）。
fn include_key_src_regex() -> Regex {
    Regex::new(r#"(?ix) ^ (?: src | file | path ) \s* : \s* "([^"]*)" "#)
        .expect("valid include src regex")
}

/// 从 `Include {` 之后的第一个字符开始查找 `}` 之前的块体（此处块体内不含花括号）。
///
/// 返回块体字符串；若未找到配平的 `}` 则返回 `None`。
fn extract_block_body(remainder: &str) -> Option<String> {
    let end = remainder.find('}')?;
    Some(remainder[..end].trim().to_string())
}

/// 解析块体得到被引用文件的路径字符串。
///
/// 支持两种写法：
/// - `src: "path"`（或 `file` / `path` 键）；
/// - `"path"`（省略键的简写）。
fn parse_include_src(body: &str) -> Option<String> {
    if let Some(caps) = include_key_src_regex().captures(body) {
        return Some(caps[1].to_string());
    }
    // 简写：整块体即为被双引号包裹的路径
    let trimmed = body.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        return Some(trimmed[1..trimmed.len() - 1].to_string());
    }
    None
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

/// [`expand_includes`] 的**依赖追踪**版本（advice §7）。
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

    let block_re = include_block_regex();
    let mut result = content.to_string();
    let mut cursor = 0usize;

    // 迭代查找 Include 块；每次将展开结果替换进结果串后，游标前进到替换内容之后，
    // 因此已展开内容不会被重复扫描，仅继续查找其后剩余的 Include。
    while let Some(caps) = block_re.find(&result[cursor..]) {
        let whole_start = cursor + caps.start();
        let brace_end = caps.end() + cursor; // `{` 之后的位置

        let body = extract_block_body(&result[brace_end..]).ok_or_else(|| {
            "Malformed Include: missing closing '}'".to_string()
        })?;
        let body_end = brace_end + result[brace_end..].find('}').expect("find('}') confirmed above");
        let whole_end = body_end + 1; // 含右花括号

        let src = parse_include_src(&body).ok_or_else(|| {
            format!(
                "Invalid Include: expected `Include {{ src: \"path.ui\" }}` or `Include {{ \"path.ui\" }}`, got `Include {{ {} }}`",
                body
            )
        })?;

        let path = base_dir.join(&src);
        let key = normalizer(&path);
        if !visited.insert(key.clone()) {
            return Err(format!(
                "Circular include detected: '{}'",
                path.display()
            ));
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
        let included_expanded = expand_impl(
            &included,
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
}
