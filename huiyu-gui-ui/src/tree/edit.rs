//! M9·B4 编辑操作与撤销（命令模式）。
//!
//! 全部编辑（改属性 / 插入 / 删除 / 移动子件）建模为 [Edit] 命令，作用于 [A1 无损 CST](super::ast)；
//! [Editor] 维护统一 undo/redo 栈。**往返无损**由「任意操作序列撤销到任意中间态，其规范化文本
//! `to_styled` 与重放该中间态完全一致，且每步产物 parse→serialize 字节自洽」保证（见末尾门禁测试）。
//!
//! 命令自存足够快照以 revert（SetAttr 存旧值原文、Insert/Remove 存节点原文、Move 存 from/to）；
//! 采用线性 LIFO 撤销栈，路径寻址在逆序回退下保持稳定（标准命令模式前提）。

use super::ast::{UiDocument, UiNode};

/// 一条编辑命令。
#[derive(Debug, Clone)]
pub enum Edit {
    /// 设置节点属性：`old_raw=None` 表示该属性原不存在（撤销时删除）。
    SetAttr {
        node_path: Vec<usize>,
        key: String,
        old_raw: Option<String>,
        new_raw: String,
    },
    /// 在 `parent_path`（空=根层）第 `index` 子位插入节点（原文快照）。
    InsertNode {
        parent_path: Vec<usize>,
        index: usize,
        node_text: String,
    },
    /// 删除 `node_path` 指向节点（原文快照供撤销）。
    RemoveNode {
        node_path: Vec<usize>,
        removed_text: String,
    },
    /// 在 `parent_path` 下把第 `from` 子移到 `to`。
    MoveChild {
        parent_path: Vec<usize>,
        from: usize,
        to: usize,
    },
}

/// 从根/父路径 + 子索引拼出完整节点路径。
fn join_path(parent: &[usize], child: usize) -> Vec<usize> {
    let mut p = parent.to_vec();
    p.push(child);
    p
}

fn parse_single_node(text: &str) -> Option<UiNode> {
    UiDocument::parse(text).roots.into_iter().next()
}

impl Edit {
    /// 应用命令。成功返回 true（定位失败返回 false，调用方据此不入栈）。
    pub fn apply(&self, doc: &mut UiDocument) -> bool {
        match self {
            Edit::SetAttr { node_path, key, new_raw, .. } => {
                if let Some(node) = doc.node_at_mut(node_path) {
                    node.set_attr_raw(key, new_raw);
                    true
                } else {
                    false
                }
            }
            Edit::InsertNode { parent_path, index, node_text } => {
                match parse_single_node(node_text) {
                    Some(node) => {
                        doc.insert_node(parent_path, *index, node);
                        true
                    }
                    None => false,
                }
            }
            Edit::RemoveNode { node_path, .. } => doc.remove_node(node_path).is_some(),
            Edit::MoveChild { parent_path, from, to } => {
                let node = match doc.node_at_mut(parent_path) {
                    Some(p) => p.remove_child(*from),
                    None => return false,
                };
                match node {
                    Some(n) => {
                        if let Some(p) = doc.node_at_mut(parent_path) {
                            p.insert_child(*to, n);
                            true
                        } else {
                            false
                        }
                    }
                    None => false,
                }
            }
        }
    }

    /// 撤销命令（apply 的逆操作）。
    pub fn revert(&self, doc: &mut UiDocument) -> bool {
        match self {
            Edit::SetAttr { node_path, key, old_raw, .. } => {
                if let Some(node) = doc.node_at_mut(node_path) {
                    match old_raw {
                        Some(old) => node.set_attr_raw(key, old),
                        None => {
                            node.remove_attr(key);
                        }
                    }
                    true
                } else {
                    false
                }
            }
            Edit::InsertNode { parent_path, index, .. } => {
                let path = join_path(parent_path, *index);
                doc.remove_node(&path).is_some()
            }
            Edit::RemoveNode { node_path, removed_text } => {
                match parse_single_node(removed_text) {
                    Some(node) => {
                        let idx = *node_path.last().unwrap();
                        let parent = &node_path[..node_path.len() - 1];
                        doc.insert_node(parent, idx, node);
                        true
                    }
                    None => false,
                }
            }
            Edit::MoveChild { parent_path, from, to } => {
                // 逆移动：把当前第 to 个移回第 from 个。
                let node = match doc.node_at_mut(parent_path) {
                    Some(p) => p.remove_child(*to),
                    None => return false,
                };
                match node {
                    Some(n) => {
                        if let Some(p) = doc.node_at_mut(parent_path) {
                            p.insert_child(*from, n);
                            true
                        } else {
                            false
                        }
                    }
                    None => false,
                }
            }
        }
    }
}

/// 带撤销栈的文档编辑器。
#[derive(Debug, Clone, Default)]
pub struct Editor {
    pub doc: UiDocument,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl Editor {
    pub fn new(doc: UiDocument) -> Editor {
        Editor { doc, undo: Vec::new(), redo: Vec::new() }
    }

    /// 通用执行：apply 成功才入 undo 栈并清空 redo。
    pub fn exec(&mut self, e: Edit) -> bool {
        if e.apply(&mut self.doc) {
            self.undo.push(e);
            self.redo.clear();
            true
        } else {
            false
        }
    }

    /// 读取节点某属性当前值原文（供构造 SetAttr 的 old_raw 快照）。
    pub fn attr_value(&self, node_path: &[usize], key: &str) -> Option<String> {
        self.doc.node_at(node_path)?.find_attr(key).map(|a| a.value_text().trim().to_string())
    }

    /// 改/增属性（自动捕获旧值快照）。
    pub fn set_attr(&mut self, node_path: &[usize], key: &str, new_raw: &str) -> bool {
        let old_raw = self.attr_value(node_path, key);
        self.exec(Edit::SetAttr {
            node_path: node_path.to_vec(),
            key: key.to_string(),
            old_raw,
            new_raw: new_raw.to_string(),
        })
    }

    /// 插入节点（原文）。parent_path 空表示根层。
    pub fn insert_node(&mut self, parent_path: &[usize], index: usize, node_text: &str) -> bool {
        self.exec(Edit::InsertNode {
            parent_path: parent_path.to_vec(),
            index,
            node_text: node_text.to_string(),
        })
    }

    /// 删除节点（自动捕获原文快照）。
    pub fn remove_node(&mut self, node_path: &[usize]) -> bool {
        let removed_text = match self.doc.node_at(node_path) {
            Some(n) => n.serialize(),
            None => return false,
        };
        self.exec(Edit::RemoveNode { node_path: node_path.to_vec(), removed_text })
    }

    /// 移动子节点。
    pub fn move_child(&mut self, parent_path: &[usize], from: usize, to: usize) -> bool {
        self.exec(Edit::MoveChild { parent_path: parent_path.to_vec(), from, to })
    }

    /// 撤销一步。
    pub fn undo(&mut self) -> bool {
        match self.undo.pop() {
            Some(e) => {
                let ok = e.revert(&mut self.doc);
                self.redo.push(e);
                ok
            }
            None => false,
        }
    }

    /// 重做一步。
    pub fn redo(&mut self) -> bool {
        match self.redo.pop() {
            Some(e) => {
                let ok = e.apply(&mut self.doc);
                self.undo.push(e);
                ok
            }
            None => false,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 断言文档当前结构 parse→serialize 字节自洽（无损不变式在每步成立）。
    fn assert_lossless(doc: &UiDocument) {
        let s = doc.serialize();
        let again = UiDocument::parse(&s);
        assert_eq!(again.serialize(), s, "parse→serialize 非自洽");
        // 规范化文本亦为不动点。
        let st = doc.to_styled();
        assert_eq!(UiDocument::parse(&st).to_styled(), st, "to_styled 非不动点");
    }

    #[test]
    fn set_attr_undo_redo_roundtrip() {
        let src = "Button {\n    text: \"hi\"\n    width: 100px\n}\n";
        let start = UiDocument::parse(src).to_styled();
        let mut ed = Editor::new(UiDocument::parse(src));
        assert_lossless(&ed.doc);

        assert!(ed.set_attr(&[0], "text", "\"改\""));
        assert!(ed.doc.to_styled().contains("text: \"改\""));
        assert_lossless(&ed.doc);

        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start, "撤销后应回到初始规范化文本");
        assert!(ed.redo());
        assert!(ed.doc.to_styled().contains("text: \"改\""));
    }

    #[test]
    fn set_attr_on_missing_then_undo_removes() {
        let src = "Label { text: \"A\" }\n";
        let start = UiDocument::parse(src).to_styled();
        let mut ed = Editor::new(UiDocument::parse(src));
        assert!(ed.set_attr(&[0], "color", "#fff")); // 原无 color
        assert!(ed.doc.to_styled().contains("color: #fff"));
        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start, "撤销新增属性应彻底移除");
    }

    #[test]
    fn insert_remove_roundtrip() {
        let src = "VLayout {\n    Label { text: \"A\" }\n}\n";
        let start = UiDocument::parse(src).to_styled();
        let mut ed = Editor::new(UiDocument::parse(src));

        // 在根（VLayout，路径 [0]）第 1 子位插入 Button。
        assert!(ed.insert_node(&[0], 1, "Button { text: \"B\" }"));
        assert_eq!(ed.doc.node_at(&[0]).unwrap().child_count(), 2);
        assert_lossless(&ed.doc);

        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start, "撤销插入后回到初始");

        assert!(ed.redo());
        assert_eq!(ed.doc.node_at(&[0]).unwrap().child_count(), 2);
    }

    #[test]
    fn remove_roundtrip_restores_exact() {
        let src = "VLayout {\n    Label { text: \"A\" }\n    Button { text: \"B\" }\n}\n";
        let mut ed = Editor::new(UiDocument::parse(src));
        let before = ed.doc.to_styled();
        // 删除第二个子（路径 [0,1]）。
        assert!(ed.remove_node(&[0, 1]));
        assert_eq!(ed.doc.node_at(&[0]).unwrap().child_count(), 1);
        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), before, "撤销删除应精确还原");
    }

    #[test]
    fn move_child_roundtrip() {
        let src = "VLayout {\n    Label { text: \"A\" }\n    Button { text: \"B\" }\n    Image { src: \"x\" }\n}\n";
        let start = UiDocument::parse(src).to_styled();
        let mut ed = Editor::new(UiDocument::parse(src));
        // 把第 0 个子移到末尾（to=2）。
        assert!(ed.move_child(&[0], 0, 2));
        let tags: Vec<&str> = ed.doc.node_at(&[0]).unwrap().children().iter().map(|c| c.tag_name()).collect();
        assert_eq!(tags, vec!["Button", "Image", "Label"], "{:?}", tags);
        assert_lossless(&ed.doc);
        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start, "撤销移动恢复原序");
    }

    #[test]
    fn partial_undo_to_intermediate_state() {
        let src = "VLayout {\n    Label { text: \"A\" }\n}\n";
        let mut ed = Editor::new(UiDocument::parse(src));

        // 独立构造「仅第 1 步」的期望态。
        let mut ref_ed = Editor::new(UiDocument::parse(src));
        ref_ed.set_attr(&[0], "text", "\"A1\"");
        let state_after_1 = ref_ed.doc.to_styled();

        ed.set_attr(&[0], "text", "\"A1\""); // step1
        ed.set_attr(&[0], "color", "#fff"); // step2
        ed.insert_node(&[0], 1, "Button { text: \"B\" }"); // step3
        assert_lossless(&ed.doc);

        ed.undo(); // undo step3
        ed.undo(); // undo step2
        assert_eq!(ed.doc.to_styled(), state_after_1, "撤销到中间态应与重放一致");
        assert_eq!(ed.undo_depth(), 1);
        assert_lossless(&ed.doc);
    }
}
