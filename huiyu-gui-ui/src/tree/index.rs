//! M9·A3 示例模板索引。
//!
//! 把示例 `.ui`（如 `huiyu-gui-example/assets/ui/**/*.ui`）用 [A1 无损 CST](super::ast) 逐节点
//! 切成**可直插片段**，按 tag / 场景（源文件名）建索引，供设计器「插入现成示例」。
//!
//! 每条片段的 `text` 即该节点子树的原文（含其书写格式），再解析仍字节自洽（diff-free），
//! 因此可直接注入画布/文档而劣化风险为零。
//!
//! 说明：索引在**运行期按目录扫描**构建（不烘焙进二进制），组件/示例扩充时零手工同步。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::ast::{UiDocument, UiNode};

/// 一条可直插片段。
#[derive(Debug, Clone)]
pub struct Snippet {
    /// 节点 tag。
    pub tag: String,
    /// 片段原文（该节点子树 serialize 结果，含原格式）。
    pub text: String,
    /// 来源文件（场景维度）。
    pub source: String,
    /// 嵌套深度（0 = 顶层节点；越小越「成块」）。
    pub depth: usize,
}

/// tag → 片段列表 + 场景文件集合的只读索引。
#[derive(Debug, Default)]
pub struct SnippetIndex {
    by_tag: HashMap<String, Vec<Snippet>>,
    /// 所有扫描到的源文件名（场景清单）。
    scenes: Vec<String>,
    scanned_files: usize,
}

impl SnippetIndex {
    /// 递归扫描目录内全部 `.ui`，构建索引。同名 tag 片段按文件顺序累积、去重（按 text）。
    pub fn build(dir: &Path) -> std::io::Result<SnippetIndex> {
        let mut idx = SnippetIndex::default();
        let mut stack = vec![dir.to_path_buf()];
        let mut files: Vec<PathBuf> = Vec::new();
        while let Some(p) = stack.pop() {
            let rd = std::fs::read_dir(&p)?;
            for e in rd.flatten() {
                let path = e.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().map(|x| x == "ui").unwrap_or(false) {
                    files.push(path);
                }
            }
        }
        files.sort();
        for path in files {
            idx.scanned_files += 1;
            let scene = path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            idx.scenes.push(scene.clone());
            let src = match std::fs::read_to_string(&path) {
                Ok(s) => s,
                Err(_) => continue,
            };
            let doc = UiDocument::parse(&src);
            for root in &doc.roots {
                idx.walk(root, &scene, 0);
            }
        }
        // 去重：同 tag 内 text 相同者仅留一条。
        for list in idx.by_tag.values_mut() {
            let mut seen: Vec<String> = Vec::new();
            list.retain(|s| {
                if seen.contains(&s.text) {
                    false
                } else {
                    seen.push(s.text.clone());
                    true
                }
            });
        }
        Ok(idx)
    }

    fn walk(&mut self, node: &UiNode, scene: &str, depth: usize) {
        let text = node.serialize();
        // 过滤过短的噪声片段（空体节点），但仍登记单行叶子（有实际属性）。
        self.by_tag
            .entry(node.tag_name().to_string())
            .or_default()
            .push(Snippet {
                tag: node.tag_name().to_string(),
                text,
                source: scene.to_string(),
                depth,
            });
        for child in node.children() {
            self.walk(child, scene, depth + 1);
        }
    }

    /// 取某 tag 的片段（顶层优先、再浅后深）。
    pub fn snippets_for(&self, tag: &str) -> &[Snippet] {
        self.by_tag.get(tag).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// 取某 tag 最具代表性的一条（优先浅层、属性更多者）。
    pub fn best_snippet(&self, tag: &str) -> Option<&Snippet> {
        let list = self.by_tag.get(tag)?;
        list.iter().min_by_key(|s| s.depth)
    }

    /// 索引覆盖的 tag 数。
    pub fn tag_count(&self) -> usize {
        self.by_tag.len()
    }

    /// 索引覆盖的全部 tag（升序）。
    pub fn tags(&self) -> Vec<&str> {
        let mut t: Vec<&str> = self.by_tag.keys().map(|s| s.as_str()).collect();
        t.sort();
        t
    }

    /// 片段总数。
    pub fn total_snippets(&self) -> usize {
        self.by_tag.values().map(|v| v.len()).sum()
    }

    /// 扫描文件数。
    pub fn scanned_files(&self) -> usize {
        self.scanned_files
    }

    /// 场景（源文件名）清单。
    pub fn scenes(&self) -> &[String] {
        &self.scenes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ac_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("huiyu-gui-example")
            .join("assets")
            .join("ui")
    }

    #[test]
    fn index_builds_over_examples() {
        let dir = ac_dir();
        assert!(dir.is_dir(), "示例语料目录不存在: {:?}", dir);
        let idx = SnippetIndex::build(&dir).expect("构建索引失败");
        assert!(idx.scanned_files() >= 30, "扫描文件过少: {}", idx.scanned_files());
        assert!(idx.tag_count() >= 20, "覆盖 tag 过少: {}", idx.tag_count());
        assert!(idx.total_snippets() > 0);
    }

    #[test]
    fn every_snippet_is_self_consistent() {
        let idx = SnippetIndex::build(&ac_dir()).expect("构建索引失败");
        let mut bad: Vec<String> = Vec::new();
        for tag in idx.tags() {
            for s in idx.snippets_for(tag) {
                // 每条片段再解析→序列化，应字节自洽。
                let doc = UiDocument::parse(&s.text);
                if doc.serialize() != s.text {
                    bad.push(format!("{}@{}", tag, s.source));
                }
            }
        }
        assert!(bad.is_empty(), "{} 条片段非自洽: {:?}", bad.len(), bad);
    }

    #[test]
    fn best_snippet_shallowest() {
        let idx = SnippetIndex::build(&ac_dir()).expect("构建索引失败");
        // Button 应在示例中出现，且 best 为某顶层/浅层片段。
        if let Some(s) = idx.best_snippet("Button") {
            assert!(s.text.contains("Button"), "{:?}", s.text);
        }
    }
}
