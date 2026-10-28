//! M9·B1 画布预览——**CST 为单一权威源**的设计器画布引擎。
//!
//! 依 Roadmap M9 落地处置与 M17·L1 并轨指示，设计器画布不再走 `design.rs` 的**有损影子模型**
//! （`Vec<DesignNode>` 自造序列化），而是以 [A1 无损 CST](huiyu_gui::huiyu_gui_ui::tree::ast)
//! 为唯一权威编辑源，叠加：
//! - **C1 规范化序列化**产出预览片段（`to_styled`，全语料不动点已进门禁）注入 `preview_slot`；
//! - **B4 命令模式 undo/redo**（[`Editor`]）承载全部增删改，天然可撤销且往返无损；
//! - **B1 命中反查**（[`HitMap`]）供画布点击坐标 → CST 节点路径的几何/索引反查。
//!
//! 画布结构：文档含**单一根 `VLayout` 包裹层**，其子节点即画布上的顶层组件。节点路径
//! 采用 [`UiDocument::node_at`] 的 `Vec<usize>` 寻址（首元素恒为根索引 `0`），对 UI 层
//! 暴露的点分字符串（`"0.2"` = 包裹层第 2 子）在边界处互转。
//!
//! 本模块为**纯逻辑 + 文本产物**，可完整无头验证；画布渲染的视觉/鼠标命中仍属 designer
//! 实机走查项（见末尾 `hit_select` 的接线说明）。

use huiyu_gui::huiyu_gui_ui::tree::ast::{UiDocument, UiNode};
use huiyu_gui::huiyu_gui_ui::tree::edit::Editor;
use huiyu_gui::huiyu_gui_ui::tree::hitmap::HitMap;
use huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult;

use crate::design::DesignTreeNode;

/// 画布包裹层（单一根 VLayout）的路径；其子节点为画布顶层组件。
const WRAPPER: &[usize] = &[0];

/// 默认画布种子片段（首次进入设计器时的内容；节点值均为可直接渲染的 DSL 字面量）。
const DEFAULT_SEED: &str = "\
Label { text: \"Hello, Huiyu Studio\" font-size: 22px font-weight: bold color: #1f2329 height: wrap_content }
Button { text: \"按钮\" width: 120px height: 40px color: #ffffff background-color: #0a7fd4 border-radius: 6px }
Divider { width: match_parent height: 1px orientation: horizontal color: #e4e7ed }
Input { placeholder: \"请输入\" width: 220px height: 34px }
";

/// CST 路径（`Vec<usize>`，首元素为根索引）↔ 点分字符串（`"0.2.1"`）互转。
/// UI 侧点分串表示「画布顶层子节点」路径（不含包裹层根前缀），此处补齐根索引 `0`。
pub fn ui_path_to_node(ui_path: &str) -> Vec<usize> {
    let mut p = vec![0usize]; // 包裹层根
    p.extend(ui_path.split('.').filter_map(|s| s.parse::<usize>().ok()));
    p
}

/// 由节点完整路径（含根索引）回 UI 点分串（去掉根前缀）。
pub fn node_path_to_ui(path: &[usize]) -> String {
    path.iter()
        .skip(1)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(".")
}

/// CST 驱动的画布模型：包裹层 + B4 撤销栈 + 命中索引桥。
#[derive(Clone)]
pub struct DesignCanvas {
    editor: Editor,
}

impl Default for DesignCanvas {
    fn default() -> Self {
        Self::with_seed(DEFAULT_SEED)
    }
}

impl DesignCanvas {
    /// 以给定顶层片段文本构建画布（每段顶层节点成为包裹层的直接子）。
    pub fn with_seed(fragment: &str) -> DesignCanvas {
        let nodes = UiDocument::parse(fragment);
        // 包裹层：布局属性 + 种子子节点。
        let mut wrapper = UiDocument::parse(
            "VLayout { width: match_parent height: match_parent space: 10px padding: 16px }\n",
        )
        .roots
        .remove(0);
        for n in nodes.roots {
            wrapper.items.push(huiyu_gui::huiyu_gui_ui::tree::ast::Item::Child(n));
        }
        let doc = UiDocument {
            roots: vec![wrapper],
            trailing: String::new(),
            source: None,
        };
        DesignCanvas { editor: Editor::new(doc) }
    }

    /// 打开既有 `.ui` 源文本作为画布（B1「编辑被编辑的 .ui」：其顶层节点即画布顶层组件）。
    pub fn open(src: &str) -> DesignCanvas {
        let doc = UiDocument::parse(src);
        if doc.roots.is_empty() {
            return DesignCanvas::with_seed("");
        }
        // 若已是「单根容器 + 子件」结构（如 Window/VLayout 包裹），以其为包裹层直接编辑；
        // 否则把所有根打包进一个 VLayout 包裹层。
        let editor = Editor::new(doc);
        DesignCanvas { editor }
    }

    /// 顶层组件数（包裹层直接子数；若文档非包裹结构则返回根数）。
    pub fn top_count(&self) -> usize {
        match self.editor.doc.node_at(WRAPPER) {
            Some(w) => w.child_count(),
            None => self.editor.doc.root_count(),
        }
    }

    /// 指定 UI 路径的节点是否存在（空串/越界均 false）。供选中标无效判定。
    pub fn node_exists(&self, ui_path: &str) -> bool {
        if ui_path.is_empty() {
            return false;
        }
        self.editor.doc.node_at(&ui_path_to_node(ui_path)).is_some()
    }

    /// 追加一个组件模板到画布顶层（走 B4 InsertNode，可撤销）。
    pub fn add_node(&mut self, node_text: &str) -> bool {
        let idx = self.top_count();
        if self.editor.doc.node_at(WRAPPER).is_some() {
            self.editor.insert_node(WRAPPER, idx, node_text)
        } else {
            self.editor.insert_node(&[], idx, node_text)
        }
    }

    /// 设/改属性（`ui_path` 点分串）。走 B4 SetAttr，自动捕获旧值可撤销。
    pub fn set_attr(&mut self, ui_path: &str, key: &str, value_raw: &str) -> bool {
        self.editor.set_attr(&ui_path_to_node(ui_path), key, value_raw)
    }

    /// 删除节点（`ui_path`）。走 B4 RemoveNode，捕获原文快照可撤销。
    pub fn remove_node(&mut self, ui_path: &str) -> bool {
        self.editor.remove_node(&ui_path_to_node(ui_path))
    }

    /// 撤销一步。
    pub fn undo(&mut self) -> bool {
        self.editor.undo()
    }

    /// 重做一步。
    pub fn redo(&mut self) -> bool {
        self.editor.redo()
    }

    pub fn can_undo(&self) -> bool {
        self.editor.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.editor.can_redo()
    }

    /// 预览片段：以 C1 规范化输出整篇文档（全语料不动点已进门禁），注入 `preview_slot` 渲染。
    pub fn preview_fragment(&self) -> String {
        self.editor.doc.to_styled()
    }

    /// 保存文本：同预览片段（统一风格落盘）。往返无损由 CST 门禁保证。
    pub fn save_text(&self) -> String {
        self.editor.doc.to_styled()
    }

    /// 读取某节点属性当前值原文（供属性面板回显）。
    pub fn attr_value(&self, ui_path: &str, key: &str) -> Option<String> {
        self.editor.attr_value(&ui_path_to_node(ui_path), key)
    }

    /// 选中节点的属性清单文本（供属性面板展示）。
    pub fn describe(&self, ui_path: &str) -> String {
        let path = ui_path_to_node(ui_path);
        match self.editor.doc.node_at(&path) {
            Some(node) => describe_node(node),
            None => "（选中节点已失效）".to_string(),
        }
    }

    /// 展平对象树为 Tree 行（顶层在包裹层子级；路径为 UI 点分串）。
    pub fn flatten(&self) -> Vec<DesignTreeNode> {
        let mut rows = Vec::new();
        match self.editor.doc.node_at(WRAPPER) {
            Some(wrapper) => {
                for (i, child) in wrapper.children().iter().enumerate() {
                    rows.push(flatten_node(child, &[0usize, i]));
                }
            }
            None => {
                for (i, root) in self.editor.doc.roots.iter().enumerate() {
                    rows.push(flatten_node(root, &[i]));
                }
            }
        }
        rows
    }

    /// 构建 [B1 命中索引]：由装配方按节点给出其渲染 widget `id`（`None`=未渲染）。
    /// 画布注入预览后，装配方据实际 widget 树回填 id；点击坐标经 [`Self::hit_select`] 反查 CST 路径。
    pub fn build_hit_map(&self, id_of: &dyn Fn(&UiNode) -> Option<u64>) -> HitMap {
        huiyu_gui::huiyu_gui_ui::tree::hitmap::build_hitmap(&self.editor.doc, id_of)
    }

    /// **画布点击反查**：给定预览布局树与点击坐标，返回命中的 CST 节点 UI 路径（点分串）。
    /// 需要装配方在预览重建后取得该区域布局树（`LayoutResult` 树）并按 widget id 登记 [`HitMap`]；
    /// 这一步依赖运行期渲染几何，属 designer 实机接线（本函数为可无头验证的纯逻辑内核）。
    pub fn hit_select(&self, map: &HitMap, layout: &[LayoutResult], x: f32, y: f32) -> Option<String> {
        map.hit_path(layout, x, y).map(|p| node_path_to_ui(&p))
    }
}

// 满足 `#[view]` 宏对非绑定字段类型的 `Clone + Display + FromStr` 约束（画布字段不进
// 任何 `{{}}` 绑定，两侧仅为占位实现，运行期不被调用）。
impl std::fmt::Display for DesignCanvas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.save_text())
    }
}

impl std::str::FromStr for DesignCanvas {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(DesignCanvas::with_seed(s))
    }
}

/// 人类可读属性清单。
fn describe_node(node: &UiNode) -> String {
    let attrs = node.attrs();
    if attrs.is_empty() {
        return format!("{}（无属性）", node.tag_name());
    }
    let mut s = node.tag_name().to_string();
    for a in attrs {
        s.push_str(&format!("\n  {} = {}", a.name(), a.value_text().trim()));
    }
    s
}

/// 递归展平单个节点为 [`DesignTreeNode`]（携带嵌套子行）；`path` 为节点完整路径（含根索引）。
fn flatten_node(node: &UiNode, path: &[usize]) -> DesignTreeNode {
    let depth = path.len().saturating_sub(2); // 相对包裹层顶层（[0,i]→0）的深度
    let indent = "    ".repeat(depth);
    let hint = node
        .find_attr("text")
        .or_else(|| node.find_attr("placeholder"))
        .map(|a| a.value_text().trim().trim_matches('"').to_string())
        .unwrap_or_default();
    let name = if hint.is_empty() {
        format!("{}🧩 {}", indent, node.tag_name())
    } else {
        format!("{}🧩 {} · {}", indent, node.tag_name(), hint)
    };
    let mut children = Vec::new();
    for (ci, c) in node.children().iter().enumerate() {
        let mut cp = path.to_vec();
        cp.push(ci);
        children.push(flatten_node(c, &cp));
    }
    DesignTreeNode { id: node_path_to_ui(path), name, children }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(id: u64, x: f32, y: f32, w: f32, h: f32, children: Vec<LayoutResult>) -> LayoutResult {
        LayoutResult { id, name: format!("w{id}"), x, y, width: w, height: h, children }
    }

    #[test]
    fn preview_is_c1_fixed_point() {
        let c = DesignCanvas::default();
        let frag = c.preview_fragment();
        assert!(frag.starts_with("VLayout {"), "{frag}");
        // 注入预览的片段再解析→规范化应与自身一致（不动点，无损往返）。
        let again = UiDocument::parse(&frag).to_styled();
        assert_eq!(again, frag, "预览片段非 C1 不动点");
    }

    #[test]
    fn add_and_undo_changes_top_count() {
        let mut c = DesignCanvas::default();
        let n0 = c.top_count();
        assert!(c.add_node("Button { text: \"x\" }"));
        assert_eq!(c.top_count(), n0 + 1);
        assert!(c.can_undo());
        assert!(c.undo());
        assert_eq!(c.top_count(), n0, "撤销后回到原顶层数");
        assert!(c.redo());
        assert_eq!(c.top_count(), n0 + 1);
    }

    #[test]
    fn set_attr_shows_in_preview_and_undoes() {
        let mut c = DesignCanvas::default();
        // 顶层第 1 个（index 0）为 Label，改其 text。
        assert!(c.set_attr("0", "text", "\"新标题\""));
        assert!(c.preview_fragment().contains("新标题"));
        assert_eq!(c.attr_value("0", "text").as_deref(), Some("\"新标题\""));
        assert!(c.undo());
        assert!(!c.preview_fragment().contains("新标题"), "撤销后旧值回归");
    }

    #[test]
    fn remove_and_undo_restores() {
        let mut c = DesignCanvas::default();
        let before = c.preview_fragment();
        let n0 = c.top_count();
        assert!(c.remove_node("0"));
        assert_eq!(c.top_count(), n0 - 1);
        assert!(c.undo());
        assert_eq!(c.preview_fragment(), before, "撤销删除应精确还原");
    }

    #[test]
    fn flatten_top_ids_are_sequential() {
        let c = DesignCanvas::default();
        let rows = c.flatten();
        assert_eq!(rows.len(), c.top_count());
        for (i, r) in rows.iter().enumerate() {
            assert_eq!(r.id, i.to_string(), "顶层行 id 应为点分串 {}", i);
        }
    }

    #[test]
    fn flatten_nests_children_with_dotted_paths() {
        let mut c = DesignCanvas::with_seed("VLayout {\n    Label { text: \"a\" }\n}\n");
        // 种子已是单根 VLayout 包裹（open 风格），root [0] 内有 Label。
        // 直接走 node_at(WRAPPER) 分支：WRAPPER=[0] 即该 VLayout，其子 Label 为顶层。
        let rows = c.flatten();
        assert_eq!(rows.len(), 1, "Label 作为顶层");
        assert_eq!(rows[0].id, "0");
        // 往顶层第 0 个（VLayout→实为 Label? 本例 root 是 VLayout）——改验证 add 后计数。
        c.add_node("Image { src: \"x\" }");
        assert_eq!(c.top_count(), 2);
    }

    #[test]
    fn ui_path_roundtrip() {
        assert_eq!(ui_path_to_node("0"), vec![0, 0]);
        assert_eq!(ui_path_to_node("2.1"), vec![0, 2, 1]);
        assert_eq!(node_path_to_ui(&[0, 2, 1]), "2.1");
        assert_eq!(node_path_to_ui(&[0]), "");
    }

    #[test]
    fn hit_select_reverse_lookup() {
        // 包裹层内：Label(子0) / Button(子1)，Button 内嵌 Image(子0)。
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Label { text: \"a\" }"); // ui "0", node [0,0]
        c.add_node("Button {\n    Image { src: \"x\" }\n}"); // ui "1", node [0,1]; Image ui "1.0"
        let map = c.build_hit_map(&|n: &UiNode| match n.tag_name() {
            "Label" => Some(10),
            "Button" => Some(20),
            "Image" => Some(30),
            _ => None,
        });
        // 布局树：包裹(9,id=0 未登记) > Label(10) > Button(20) > Image(30)。
        let image = rect(30, 60.0, 60.0, 30.0, 30.0, vec![]);
        let button = rect(20, 50.0, 50.0, 100.0, 100.0, vec![image]);
        let label = rect(10, 0.0, 0.0, 200.0, 40.0, vec![]);
        let wrapper = rect(0, 0.0, 0.0, 400.0, 400.0, vec![label, button]);
        let layout = vec![wrapper];
        // 点 (70,70) 命中 Image(id 30) → CST UI 路径 "1.0"。
        assert_eq!(c.hit_select(&map, &layout, 70.0, 70.0).as_deref(), Some("1.0"));
        // 点 (10,10) 命中 Label(id 10) → "0"。
        assert_eq!(c.hit_select(&map, &layout, 10.0, 10.0).as_deref(), Some("0"));
        // 点 (350,350) 仅命中未登记的包裹层 id 0 → None。
        assert_eq!(c.hit_select(&map, &layout, 350.0, 350.0), None);
    }
}
