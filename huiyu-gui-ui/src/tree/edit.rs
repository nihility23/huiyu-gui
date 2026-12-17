//!  编辑操作与撤销（命令模式）。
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
    /// **复合命令**：把多次编辑合成一条撤销/重做单位（拖拽全程、批量改属性、包裹等）。
    /// 应用时顺序执行、任一步失败即逆序回滚已应用项；撤销时逆序回退。
    Batch(Vec<Edit>),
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

/// P2-7 跨父 reparent 的 `x`/`y` 坐标换算策略。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReparentCoord {
    /// 保持原样（两端父布局同类，坐标语义一致）。
    Keep,
    /// 丢弃 `x`/`y`（FloatLayout → 顺序布局：顺序布局不消费 x/y，留着只是死属性）。
    DropXY,
    /// 写入新父坐标（顺序布局 → FloatLayout：由应用侧按渲染几何换算出的新父内局部坐标）。
    SetXY(f32, f32),
}

/// 按源/目标父布局类型给出默认坐标策略（P2-7 钩子，纯函数可无头验证）：
/// - 源 `FloatLayout` → 目标顺序布局：`DropXY`（丢弃死属性）；
/// - 源顺序布局 → 目标 `FloatLayout`：`SetXY`（用调用方按渲染几何算出的新父局部坐标，缺省 `(0,0)`）；
/// - 其余（同类布局）：`Keep`。
pub fn reparent_coord_for(
    src_parent_tag: &str,
    dst_parent_tag: &str,
    new_xy: Option<(f32, f32)>,
) -> ReparentCoord {
    let src_float = src_parent_tag == "FloatLayout";
    let dst_float = dst_parent_tag == "FloatLayout";
    match (src_float, dst_float) {
        (true, false) => ReparentCoord::DropXY,
        (false, true) => {
            let (x, y) = new_xy.unwrap_or((0.0, 0.0));
            ReparentCoord::SetXY(x, y)
        }
        _ => ReparentCoord::Keep,
    }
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
            Edit::Batch(edits) => {
                for (i, e) in edits.iter().enumerate() {
                    if !e.apply(doc) {
                        // 失败回滚：把已应用的前 `i` 条逆序撤销，文档回到批前态。
                        for prev in edits[..i].iter().rev() {
                            prev.revert(doc);
                        }
                        return false;
                    }
                }
                true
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
            Edit::Batch(edits) => {
                // 逆序回退每个子命令；尽量把整批都退完再报结果。
                let mut ok = true;
                for e in edits.iter().rev() {
                    ok &= e.revert(doc);
                }
                ok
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
    /// 批处理栈（支持嵌套）：每层收集批内已执行的命令，顶层结束时合并入 undo 栈。
    batch: Vec<Vec<Edit>>,
}

impl Editor {
    pub fn new(doc: UiDocument) -> Editor {
        Editor { doc, undo: Vec::new(), redo: Vec::new(), batch: Vec::new() }
    }

    /// 通用执行：apply 成功才入栈并清空 redo；处于批处理中时暂存进当前批（待 `end_batch` 合并入栈）。
    pub fn exec(&mut self, e: Edit) -> bool {
        if e.apply(&mut self.doc) {
            if let Some(top) = self.batch.last_mut() {
                top.push(e);
            } else {
                self.undo.push(e);
                self.redo.clear();
            }
            true
        } else {
            false
        }
    }

    /// 开启一个批处理（可嵌套）。批内命令即时生效但暂存，`end_batch` 时合并为**一步撤销**。
    pub fn begin_batch(&mut self) {
        self.batch.push(Vec::new());
    }

    /// 结束当前批：空批不入栈；仅一条时折叠为该命令本身；多条合成 [`Edit::Batch`]。
    /// 嵌套时把合并结果并入上一层批，仅最外层真正压入 undo 栈并清空 redo。
    /// 返回 true 表示本次结束把一条命令提交进了 undo 栈。
    pub fn end_batch(&mut self) -> bool {
        let Some(top) = self.batch.pop() else {
            return false;
        };
        if top.is_empty() {
            return false;
        }
        let cmd = if top.len() == 1 {
            top.into_iter().next().expect("len == 1")
        } else {
            Edit::Batch(top)
        };
        if let Some(parent) = self.batch.last_mut() {
            parent.push(cmd);
            false
        } else {
            self.undo.push(cmd);
            self.redo.clear();
            true
        }
    }

    /// 放弃当前批：把批内已应用的命令**逆序回滚**且不入 undo 栈（用于失败收尾/异常中断）。
    pub fn abort_batch(&mut self) -> bool {
        let Some(top) = self.batch.pop() else {
            return false;
        };
        let mut ok = true;
        for e in top.iter().rev() {
            ok &= e.revert(&mut self.doc);
        }
        ok
    }

    /// 当前是否在批处理中（诊断/断言用）。
    pub fn in_batch(&self) -> bool {
        !self.batch.is_empty()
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

    /// 某父路径（空=根层）当前直接子件数。
    fn child_count_of(&self, parent_path: &[usize]) -> usize {
        if parent_path.is_empty() {
            self.doc.root_count()
        } else {
            self.doc.node_at(parent_path).map(|n| n.child_count()).unwrap_or(0)
        }
    }

    /// **P2-7 跨父 reparent 原子原语**：把 `from_path` 节点移到 `new_parent`（空=根层）第 `idx` 子位。
    ///
    /// `idx` 语义与 [`Self::move_child`] 的 `to` 一致：**节点已从原父移除后**目标父子列表里的插入位置
    /// （越界夹到末尾）。同一父下退化为重排（`from == to` 无变化不入撤销栈）；跨父为原子复合命令
    /// （`RemoveNode + InsertNode`），整段**一步撤销/重做**，任一步失败即整体回滚、文档不变。
    /// 非法输入（源/目标父路径无效、把节点移进自身子树）返回 false 且不改文档。
    pub fn reparent(&mut self, from_path: &[usize], new_parent: &[usize], idx: usize) -> bool {
        self.reparent_with_coord(from_path, new_parent, idx, ReparentCoord::Keep)
    }

    /// [`Self::reparent`] 的坐标换算版：按 `coord` 在插入前调整节点 `x`/`y`（见 [`ReparentCoord`]）。
    pub fn reparent_with_coord(
        &mut self,
        from_path: &[usize],
        new_parent: &[usize],
        idx: usize,
        coord: ReparentCoord,
    ) -> bool {
        if from_path.is_empty() || self.doc.node_at(from_path).is_none() {
            return false;
        }
        // 不能移入自身或自身子树（new_parent 以 from_path 为前缀）。
        if new_parent.len() >= from_path.len() && new_parent[..from_path.len()] == *from_path {
            return false;
        }
        if !new_parent.is_empty() && self.doc.node_at(new_parent).is_none() {
            return false;
        }
        let old_parent = &from_path[..from_path.len() - 1];
        let from_idx = from_path[from_path.len() - 1];
        // 目标父路径在「源节点先被删」后的重映射：源与目标父同祖父、且目标父是源之后的兄弟时下标 -1。
        let mut target_parent = new_parent.to_vec();
        if target_parent.len() >= from_path.len()
            && target_parent[..from_path.len() - 1] == *old_parent
            && target_parent[from_path.len() - 1] > from_idx
        {
            target_parent[from_path.len() - 1] -= 1;
        }
        let same_parent = old_parent == new_parent;
        let count = self.child_count_of(&target_parent);
        // 同一父：移除自身后剩余 count-1 个，合法插入位 0..=count-1；跨父：目标子列表未变，0..=count。
        let insert_idx = if same_parent {
            let max_pos = count.saturating_sub(1);
            let to = idx.min(max_pos);
            if to == from_idx {
                return true; // 原位无变化：不入撤销栈
            }
            to
        } else {
            idx.min(count)
        };
        let Some(src) = self.doc.node_at(from_path) else {
            return false;
        };
        let mut node = src.clone();
        match coord {
            ReparentCoord::Keep => {}
            ReparentCoord::DropXY => {
                node.remove_attr("x");
                node.remove_attr("y");
            }
            ReparentCoord::SetXY(x, y) => {
                let nx = x.max(0.0).round() as i64;
                let ny = y.max(0.0).round() as i64;
                node.set_attr_raw("x", &format!("{nx}px"));
                node.set_attr_raw("y", &format!("{ny}px"));
            }
        }
        let removed_text = src.serialize();
        let edit = Edit::Batch(vec![
            Edit::RemoveNode { node_path: from_path.to_vec(), removed_text },
            Edit::InsertNode { parent_path: target_parent, index: insert_idx, node_text: node.serialize() },
        ]);
        self.exec(edit)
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

    /// 批处理：批内多条命令即时生效，`end_batch` 后合成**一条**命令，一次撤销/重做回到批前后。
    #[test]
    fn batch_merges_many_edits_into_one_undo_step() {
        let src = "VLayout {\n    Label { text: \"A\" }\n    Button { text: \"B\" }\n}\n";
        let start = UiDocument::parse(src).to_styled();
        let mut ed = Editor::new(UiDocument::parse(src));
        assert_eq!(ed.undo_depth(), 0);

        ed.begin_batch();
        assert!(ed.in_batch());
        assert!(ed.set_attr(&[0, 0], "text", "\"A1\""));
        assert!(ed.set_attr(&[0, 1], "text", "\"B1\""));
        assert!(ed.insert_node(&[0], 2, "Image { src: \"x\" }"));
        // 批内命令即时生效，但尚未入 undo 栈。
        assert_eq!(ed.undo_depth(), 0, "批内不得提前入栈");
        assert!(ed.doc.to_styled().contains("A1"));
        assert_eq!(ed.doc.node_at(&[0]).unwrap().child_count(), 3);
        assert_lossless(&ed.doc);

        assert!(ed.end_batch(), "顶层非空批应提交一条命令");
        assert!(!ed.in_batch());
        assert_eq!(ed.undo_depth(), 1, "整批只占一步撤销");
        let after = ed.doc.to_styled();

        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start, "一次撤销回到批前");
        assert_lossless(&ed.doc);
        assert!(ed.redo());
        assert_eq!(ed.doc.to_styled(), after, "一次重做回到批后");
        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start);
    }

    /// 批处理：空批不入栈；单条批折叠为该命令；嵌套批合进最外层一条。
    #[test]
    fn batch_nested_empty_and_single_are_collapsed() {
        let src = "Button { text: \"hi\" }\n";
        let mut ed = Editor::new(UiDocument::parse(src));

        // 空批：零入栈
        ed.begin_batch();
        assert!(!ed.end_batch());
        assert_eq!(ed.undo_depth(), 0);

        // 单条批：折叠为原命令（仍是一步）
        ed.begin_batch();
        assert!(ed.set_attr(&[0], "color", "#fff"));
        assert!(ed.end_batch());
        assert_eq!(ed.undo_depth(), 1);

        // 嵌套批：内层 end 不提交，外层 end 后整棵合并成一步
        let depth = ed.undo_depth();
        ed.begin_batch();
        assert!(ed.set_attr(&[0], "text", "\"n1\""));
        ed.begin_batch();
        assert!(ed.set_attr(&[0], "text", "\"n2\""));
        assert!(!ed.end_batch(), "内层结束不提交 undo");
        assert_eq!(ed.undo_depth(), depth);
        assert!(ed.set_attr(&[0], "width", "80px"));
        assert!(ed.end_batch(), "外层结束提交一条");
        assert_eq!(ed.undo_depth(), depth + 1);
        assert_eq!(ed.attr_value(&[0], "text").as_deref(), Some("\"n2\""));
        assert!(ed.undo());
        assert_eq!(ed.attr_value(&[0], "text").as_deref(), Some("\"hi\""));
        assert_eq!(ed.attr_value(&[0], "width"), None);
    }

    /// P2-7：同一父下 reparent 等价于重排，一步撤销/重做，原位（from==idx）不产生撤销条目。
    #[test]
    fn reparent_same_parent_is_reorder() {
        let src = "VLayout {\n    Label { text: \"A\" }\n    Button { text: \"B\" }\n    Image { src: \"x\" }\n}\n";
        let start = UiDocument::parse(src).to_styled();
        let mut ed = Editor::new(UiDocument::parse(src));

        // 原位：返回 true 但零命令入栈。
        assert!(ed.reparent(&[0, 1], &[0], 1));
        assert_eq!(ed.undo_depth(), 0, "原位 reparent 不应入撤销栈");

        // 把第 0 子移到末尾（移除自身后的下标 2）。
        assert!(ed.reparent(&[0, 0], &[0], 2));
        let tags: Vec<&str> = ed.doc.node_at(&[0]).unwrap().children().iter().map(|c| c.tag_name()).collect();
        assert_eq!(tags, vec!["Button", "Image", "Label"], "{:?}", tags);
        assert_eq!(ed.undo_depth(), 1, "同父 reparent 一步撤销");
        assert_lossless(&ed.doc);
        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start, "撤销后恢复原序");
        assert!(ed.redo());
        assert_eq!(ed.undo_depth(), 1);
    }

    /// P2-7：跨父 reparent 文本往返与一步撤销/重做；目标父路径在源删除后正确重映射。
    #[test]
    fn reparent_cross_parent_roundtrip_and_one_step_undo() {
        let src = "VLayout {\n    Label { text: \"A\" }\n    VLayout {\n        Button { text: \"B\" }\n    }\n}\n";
        let start = UiDocument::parse(src).to_styled();
        let mut ed = Editor::new(UiDocument::parse(src));

        // 把顶层第 0 子（Label）移入原来的第 1 子容器（其路径因源删除而 1→0）。
        assert!(ed.reparent(&[0, 0], &[0, 1], 0));
        // 结果：根下只剩一个 VLayout，其 child[0] 是 Label，child[1] 是 Button。
        let root = ed.doc.node_at(&[0]).unwrap();
        assert_eq!(root.child_count(), 1, "顶层只剩被移入的容器");
        let inner = ed.doc.node_at(&[0, 0]).unwrap();
        assert_eq!(inner.tag_name(), "VLayout");
        let tags: Vec<&str> = inner.children().iter().map(|c| c.tag_name()).collect();
        assert_eq!(tags, vec!["Label", "Button"], "{:?}", tags);
        assert_eq!(ed.undo_depth(), 1, "整次跨父移动只占一步撤销");
        assert_lossless(&ed.doc);
        let after = ed.doc.to_styled();

        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start, "一次撤销精确回到移动前");
        assert_lossless(&ed.doc);
        assert!(ed.redo());
        assert_eq!(ed.doc.to_styled(), after, "一次重做回到移动后");
        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start);
    }

    /// P2-7：嵌套父索引重映射（深层目标父同样被源删除影响）+ 移入自身/非法路径被拒且不改文档。
    #[test]
    fn reparent_nested_parent_remap_and_invalid_rejected() {
        let src = "VLayout {\n    Label { text: \"A\" }\n    VLayout {\n        VLayout {\n            Button { text: \"B\" }\n        }\n    }\n}\n";
        let mut ed = Editor::new(UiDocument::parse(src));
        let before = ed.doc.to_styled();

        // 把 [0,0]（Label）移入原 [0,1,0]（删源后重映射为 [0,0,0]）的首位。
        assert!(ed.reparent(&[0, 0], &[0, 1, 0], 0));
        assert_eq!(ed.doc.node_at(&[0, 0, 0]).unwrap().tag_name(), "VLayout", "目标父路径按重映射后定位");
        let tags: Vec<&str> = ed.doc
            .node_at(&[0, 0, 0])
            .unwrap()
            .children()
            .iter()
            .map(|c| c.tag_name())
            .collect();
        assert_eq!(tags, vec!["Label", "Button"], "{:?}", tags);
        assert_lossless(&ed.doc);
        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), before);

        // 非法：移入自身子树 / 源不存在 / 目标父不存在。
        assert!(!ed.reparent(&[0, 1], &[0, 1, 0], 0), "不得移入自身子树");
        assert!(!ed.reparent(&[0, 99], &[0], 0), "源不存在");
        assert!(!ed.reparent(&[0, 0], &[0, 77], 0), "目标父不存在");
        assert!(!ed.reparent(&[], &[0], 0), "空源路径");
        assert_eq!(ed.doc.to_styled(), before, "非法请求不改文档");
        assert_eq!(ed.undo_depth(), 0, "非法请求不入撤销栈");
    }

    /// P2-7：坐标换算钩子——FloatLayout 判定与 DropXY/SetXY/Keep 三档，及带坐标的 reparent 一步撤销。
    #[test]
    fn reparent_coord_hook_drops_or_writes_xy() {
        assert_eq!(reparent_coord_for("FloatLayout", "VLayout", None), ReparentCoord::DropXY);
        assert_eq!(reparent_coord_for("VLayout", "FloatLayout", Some((12.0, 34.0))), ReparentCoord::SetXY(12.0, 34.0));
        assert_eq!(reparent_coord_for("VLayout", "FloatLayout", None), ReparentCoord::SetXY(0.0, 0.0));
        assert_eq!(reparent_coord_for("VLayout", "HLayout", None), ReparentCoord::Keep);
        assert_eq!(reparent_coord_for("FloatLayout", "FloatLayout", None), ReparentCoord::Keep);

        let src = "FloatLayout {\n    Label { text: \"A\" x: 10px y: 20px }\n}\nVLayout {\n    Button { text: \"B\" }\n}\n";
        let start = UiDocument::parse(src).to_styled();
        let mut ed = Editor::new(UiDocument::parse(src));
        // FloatLayout([0]) 子 Label([0,0]) → 顺序布局根下 [1]（原第 1 根，删源后仍为 [1]）：丢弃 x/y。
        assert!(ed.reparent_with_coord(&[0, 0], &[1], 0, ReparentCoord::DropXY));
        let moved = ed.doc.node_at(&[1, 0]).unwrap();
        assert_eq!(moved.tag_name(), "Label");
        assert!(moved.find_attr("x").is_none(), "DropXY 应移除 x");
        assert!(moved.find_attr("y").is_none(), "DropXY 应移除 y");
        assert_lossless(&ed.doc);
        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start, "一步撤销还原 x/y 原文");

        // 反向：顺序布局 → FloatLayout，按 SetXY 写入新父局部坐标。
        assert!(ed.reparent_with_coord(&[1, 0], &[0], 0, ReparentCoord::SetXY(12.0, 34.0)));
        let moved = ed.doc.node_at(&[0, 0]).unwrap();
        assert_eq!(ed.attr_value(&[0, 0], "x").as_deref(), Some("12px"));
        assert_eq!(ed.attr_value(&[0, 0], "y").as_deref(), Some("34px"));
        assert!(moved.find_attr("x").is_some());
        assert_lossless(&ed.doc);
    }

    /// 失败回滚：`abort_batch` 逆序撤销批内已应用的改动且不入栈；`Batch::apply` 中途失败也回滚。
    #[test]
    fn batch_abort_and_failed_apply_roll_back() {
        let src = "VLayout {\n    Label { text: \"A\" }\n}\n";
        let start = UiDocument::parse(src).to_styled();
        let mut ed = Editor::new(UiDocument::parse(src));

        ed.begin_batch();
        assert!(ed.set_attr(&[0, 0], "text", "\"changed\""));
        assert!(ed.remove_node(&[0, 0]));
        assert!(ed.abort_batch(), "放弃批应成功");
        assert_eq!(ed.doc.to_styled(), start, "放弃批后文档应精确回到批前");
        assert_eq!(ed.undo_depth(), 0, "放弃的批不得入 undo 栈");

        // 批内一条合法 + 一条非法路径：end 后撤销/重做仍自洽（非法那条未生效未入批）。
        ed.begin_batch();
        assert!(ed.set_attr(&[0, 0], "text", "\"ok\""));
        assert!(!ed.set_attr(&[9], "text", "\"bad\""));
        assert!(ed.end_batch());
        assert!(ed.undo());
        assert_eq!(ed.doc.to_styled(), start);
    }
}
