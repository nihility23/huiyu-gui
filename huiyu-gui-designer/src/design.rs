//! 可视化设计器数据模型（Phase 4）：以结构化 [`DesignNode`] 树承载「画布」内容，
//! 序列化为 `.ui` 片段文本经 `Application::update_region("preview_slot", fragment)` 实时预览，
//! 并把片段回写磁盘 `assets/ui/canvas.ui`（crate 内 `huiyu-gui-designer/assets/ui/`）。
//!
//! 设计取舍（见实施计划「设计器：预览 + 属性编辑（非自由拖拽）」）：
//! - 组件箱点击 = 在画布根追加一段节点模板（不做画布拖放）；
//! - 预览 = 把当前节点树序列化成 `.ui` 片段，注入 ScrollView 插槽重排；
//! - 对象树 = 按路径给节点编号，展平成 Tree 行；选中节点按路径定位后编辑其属性；
//! - 属性编辑回写 = 改节点属性 → 重新序列化片段 → 刷新预览 + 落盘 canvas.ui。
//!
//! 之所以用结构化模型而非直接对磁盘文本做正则替换：文本级属性定位极易错位（缩进/引号/
//! 同名键），结构化模型可保证「所见即所得」与「回写文本」始终一致。

use huiyu_gui::huiyu_gui_macros::FieldAccessor;

/// 一个属性键值对。`value` 存 **DSL 字面量原文**（含引号/单位/颜色 `#`），序列化时原样写出：
/// 如文本属性 `text` 存 `"\"确定\""`（外层 Rust 字符串、内含 DSL 双引号），尺寸存 `120px`。
#[derive(Clone, Debug, PartialEq, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct Prop {
    pub key: String,
    pub value: String,
}

impl Prop {
    pub fn new(key: &str, value: &str) -> Prop {
        Prop { key: key.to_string(), value: value.to_string() }
    }
}

/// 画布节点：组件标签 + 属性 + 子节点。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct DesignNode {
    pub tag: String,
    pub props: Vec<Prop>,
    pub children: Vec<DesignNode>,
}

impl DesignNode {
    pub fn new(tag: &str, props: Vec<Prop>) -> DesignNode {
        DesignNode { tag: tag.to_string(), props, children: Vec::new() }
    }

    /// 读取属性值原文。
    pub fn get(&self, key: &str) -> Option<&str> {
        self.props.iter().find(|p| p.key == key).map(|p| p.value.as_str())
    }

    /// 设置属性：已存在则覆盖，否则追加。
    pub fn set(&mut self, key: &str, value: &str) {
        match self.props.iter_mut().find(|p| p.key == key) {
            Some(p) => p.value = value.to_string(),
            None => self.props.push(Prop::new(key, value)),
        }
    }

    /// 删除属性。
    pub fn remove(&mut self, key: &str) {
        self.props.retain(|p| p.key != key);
    }
}

/// 组件箱条目（List 显示读 `value` 字段，见 list.rs `display_value`）。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct PaletteItem {
    pub value: String,
    pub tag: String,
}

impl PaletteItem {
    pub fn new(label: &str, tag: &str) -> PaletteItem {
        PaletteItem { value: label.to_string(), tag: tag.to_string() }
    }
}

/// 对象树行节点（Tree 显示：`#[key] id` 存路径、`name` 存缩进后的标签名）。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct DesignTreeNode {
    #[key]
    pub id: String,
    pub name: String,
    pub children: Vec<DesignTreeNode>,
}

/// 属性面板行（B3）：由 catalog 元数据 + 当前节点值派生，`Tree.data` 驱动、可点选回填。
/// `#[key] id` 存属性名（点行即以此名暂存待编辑）；`name` 为「类型标记 + 属性名 = 当前值」展示串；
/// `section` 标记该属性来源（`own`=组件专有、`universal`=框架通用），供分组排序与着色提示。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct DesignPropRow {
    #[key]
    pub id: String,
    pub name: String,
    /// `own` / `universal`：来源分组（供行样式区分）。
    pub section: String,
}

/// 组件箱清单：(显示名, 标签)。点击据标签取 [`make_template`] 生成新节点。
pub const PALETTE: &[(&str, &str)] = &[
    ("按钮 Button", "Button"),
    ("标签 Label", "Label"),
    ("输入框 Input", "Input"),
    ("开关 Switch", "Switch"),
    ("滑块 Slider", "Slider"),
    ("进度条 ProgressBar", "ProgressBar"),
    ("下拉 Select", "Select"),
    ("分隔线 Divider", "Divider"),
    ("图片 Image", "Image"),
];

/// 按标签生成带合理默认属性的新节点（属性值均为可直接渲染的 DSL 字面量）。
pub fn make_template(tag: &str) -> DesignNode {
    let props = match tag {
        "Button" => vec![
            Prop::new("text", "\"按钮\""),
            Prop::new("width", "120px"),
            Prop::new("height", "40px"),
            Prop::new("color", "#ffffff"),
            Prop::new("background-color", "#0a7fd4"),
            Prop::new("border-radius", "6px"),
        ],
        "Label" => vec![
            Prop::new("text", "\"标签文本\""),
            Prop::new("font-size", "15px"),
            Prop::new("color", "#1f2329"),
        ],
        "Input" => vec![
            Prop::new("placeholder", "\"请输入\""),
            Prop::new("width", "220px"),
            Prop::new("height", "34px"),
        ],
        "Switch" => vec![Prop::new("checked", "true")],
        "Slider" => vec![
            Prop::new("value", "40"),
            Prop::new("width", "220px"),
        ],
        "ProgressBar" => vec![
            Prop::new("value", "60"),
            Prop::new("width", "220px"),
            Prop::new("height", "12px"),
        ],
        "Select" => vec![
            Prop::new("placeholder", "\"请选择\""),
            Prop::new("width", "200px"),
        ],
        "Divider" => vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "1px"),
            Prop::new("orientation", "horizontal"),
            Prop::new("color", "#e4e7ed"),
        ],
        "Image" => vec![
            Prop::new("src", "\"assets/image/logo.png\""),
            Prop::new("width", "80px"),
            Prop::new("height", "80px"),
        ],
        _ => Vec::new(),
    };
    DesignNode::new(tag, props)
}

/// 初始画布（首次进入设计器时的种子内容）。
pub fn default_canvas() -> Vec<DesignNode> {
    let mut title = DesignNode::new("Label", vec![
        Prop::new("text", "\"Hello, Huiyu Studio\""),
        Prop::new("font-size", "22px"),
        Prop::new("font-weight", "bold"),
        Prop::new("color", "#1f2329"),
    ]);
    title.set("height", "wrap_content");
    vec![
        title,
        make_template("Button"),
        make_template("Divider"),
        make_template("Input"),
    ]
}

/// 把节点属性序列化为 ` key: value` 串（原样写出 value 字面量）。
fn ser_props(node: &DesignNode) -> String {
    let mut s = String::new();
    for p in &node.props {
        s.push_str(&format!(" {}: {}", p.key, p.value));
    }
    s
}

/// 递归序列化节点（缩进 4 空格；无子节点写单行，有子节点写块）。
fn ser_node(node: &DesignNode, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    if node.children.is_empty() {
        out.push_str(&format!("{}{} {{{}}}\n", pad, node.tag, ser_props(node)));
        return;
    }
    out.push_str(&format!("{}{} {{{}\n", pad, node.tag, ser_props(node)));
    for c in &node.children {
        ser_node(c, indent + 4, out);
    }
    out.push_str(&format!("{}}}\n", pad));
}

/// 把整棵画布序列化为可直接注入预览插槽的 `.ui` 片段（单根 VLayout 包裹）。
pub fn serialize_fragment(nodes: &[DesignNode]) -> String {
    let mut out = String::from("VLayout { width: match_parent height: match_parent space: 10px padding: 16px\n");
    for n in nodes {
        ser_node(n, 4, &mut out);
    }
    out.push_str("}\n");
    out
}

/// 单个模板节点 → 可被 CST 解析的 DSL 原文（供 B1 CST 画布 `add_node` 使用）。
pub fn template_text(tag: &str) -> String {
    let mut s = String::new();
    ser_node(&make_template(tag), 0, &mut s);
    s
}

/// 由路径（如 `"0.2.1"`）在节点树中定位可变节点。
pub fn node_at_mut<'a>(nodes: &'a mut Vec<DesignNode>, path: &str) -> Option<&'a mut DesignNode> {
    let idx: Vec<usize> = path.split('.').filter_map(|s| s.parse::<usize>().ok()).collect();
    if idx.is_empty() {
        return None;
    }
    let mut list = nodes;
    let mut k = 0;
    loop {
        // 用路径分段值 idx[k] 定位（而非循环计数 k），否则非 0 索引会错位。
        let node = list.get_mut(idx[k])?;
        if k + 1 == idx.len() {
            return Some(node);
        }
        list = &mut node.children;
        k += 1;
    }
}

/// 把节点树展平成 Tree 行（深度缩进 + 路径 id）。
pub fn flatten_tree(nodes: &[DesignNode], prefix: &str, out: &mut Vec<DesignTreeNode>) {
    for (i, n) in nodes.iter().enumerate() {
        let path = if prefix.is_empty() { format!("{}", i) } else { format!("{}.{}", prefix, i) };
        let depth = path.matches('.').count();
        let indent = "    ".repeat(depth);
        // 摘要：优先显示 text/placeholder 属性，便于识别节点。
        let hint = n
            .get("text")
            .or_else(|| n.get("placeholder"))
            .map(|s| s.trim_matches('"').to_string())
            .unwrap_or_default();
        let name = if hint.is_empty() {
            format!("{}🧩 {}", indent, n.tag)
        } else {
            format!("{}🧩 {} · {}", indent, n.tag, hint)
        };
        let mut children = Vec::new();
        flatten_tree(&n.children, &path, &mut children);
        out.push(DesignTreeNode { id: path.clone(), name, children });
    }
}

/// 拼一段人类可读的属性清单（供属性面板展示选中节点当前属性）。
pub fn describe(node: &DesignNode) -> String {
    if node.props.is_empty() {
        return format!("{}\n（无属性）", node.tag);
    }
    let mut s = node.tag.clone();
    for p in &node.props {
        s.push_str(&format!("\n  {} = {}", p.key, p.value));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_wraps_root_and_emits_props() {
        let nodes = vec![make_template("Button")];
        let frag = serialize_fragment(&nodes);
        assert!(frag.starts_with("VLayout {"));
        assert!(frag.contains("Button {"));
        assert!(frag.contains("text: \"按钮\""));
        assert!(frag.contains("width: 120px"));
    }

    #[test]
    fn node_at_mut_sets_prop_by_path() {
        let mut nodes = default_canvas();
        // 路径 "0" 为播种的首个 Label
        {
            let n = node_at_mut(&mut nodes, "0").expect("node 0 exists");
            n.set("text", "\"改过的\"");
        }
        assert_eq!(node_at_mut(&mut nodes, "0").unwrap().get("text"), Some("\"改过的\""));
        // 非 0 顶层索引 + 嵌套路径均须正确定位（回归：曾用循环计数代替分段值致错位）
        assert_eq!(node_at_mut(&mut nodes, "2").unwrap().tag, "Divider");
        node_at_mut(&mut nodes, "1").unwrap().children.push(make_template("Label"));
        assert_eq!(node_at_mut(&mut nodes, "1.0").unwrap().tag, "Label");
        // 不存在的路径返回 None
        assert_eq!(node_at_mut(&mut nodes, "9").map(|_| ()), None);
        assert_eq!(node_at_mut(&mut nodes, "1.5").map(|_| ()), None);
    }

    #[test]
    fn flatten_assigns_paths_and_nesting() {
        let mut nodes = default_canvas();
        // 给首个节点挂一个子节点，验证路径 "0.0"
        node_at_mut(&mut nodes, "0").unwrap().children.push(make_template("Label"));
        let mut rows = Vec::new();
        flatten_tree(&nodes, "", &mut rows);
        // 顶层 4 个播种节点，且第 0 个含子节点 → 其 children 含路径 "0.0"
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].id, "0");
        assert_eq!(rows[0].children.len(), 1);
        assert_eq!(rows[0].children[0].id, "0.0");
    }

    #[test]
    fn set_inserts_then_overrides() {
        let mut n = make_template("Divider");
        n.set("color", "#ff0000");
        assert_eq!(n.get("color"), Some("#ff0000"));
        n.set("color", "#00ff00");
        assert_eq!(n.get("color"), Some("#00ff00"));
        assert_eq!(n.props.iter().filter(|p| p.key == "color").count(), 1);
        n.remove("color");
        assert_eq!(n.get("color"), None);
    }
}
