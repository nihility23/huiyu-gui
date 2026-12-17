//! 设计器组件元数据消费层（并轨：catalog 权威 + 框架无损 CST）。
//!
//! **历史影子（已于  拆除）**：本模块曾手写一整套「结构树 ↔ `.ui` 文本」的有损序列化器
//! （`Prop`/`DesignNode` AST、`ser_props`/`ser_node`/`serialize_fragment` 序列化、
//! `node_at_mut`/`flatten_tree`/`describe`/`default_canvas` 定位与展平），以及逐 tag 组件元数据
//! （手写 `PALETTE` 工具箱 + `make_template` 硬编码默认属性）。它们与框架无损 CST
//! （`huiyu-gui-ui/src/tree/ast.rs`）、组件目录（`huiyu-gui-core/src/catalog.rs`）**并行运转、必然漂移**，
//! 且无法对真实 `.ui` 做 diff-free 往返——正是  A1/A2/C1 落地后  L1/L2 要拆除的应用侧影子。
//!
//! **现职责（纯应用视图层）**：
//! - 工具箱条目 [`PaletteItem`]、对象树行 [`DesignTreeNode`]、属性面板行 [`DesignPropRow`] —— 供
//!   `List`/`Tree` 显示的视图结构（`#[derive(FieldAccessor)]` 依赖门面全路径，故留在应用侧）；
//! - [`palette_items`] —— 从 [`catalog::toolbox`] 派生内置段（零手写清单）+  第二来源追加自定义组件；
//! - [`template_text_in_layout`] —— 读 [`catalog::template`] 默认属性，经**框架 CST**
//!   （`UiNode::set_attr_raw` + `to_styled`）渲染为 `.ui` 片段；拖入布局时的尺寸自适应属交互编排、留应用侧。
//!
//! 设计器画布（`canvas.rs`）全程走 `UiDocument::parse`/`to_styled`，本模块不再复刻第二套序列化器。

use huiyu_gui::core::catalog::{self, CatalogSource};
use huiyu_gui::huiyu_gui_macros::FieldAccessor;
use huiyu_gui::huiyu_gui_ui::tree::ast::{UiDocument, UiNode};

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
/// `section` 标记该属性来源（`own`=组件专有、`param`=自定义形参、`universal`=框架通用）。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct DesignPropRow {
    #[key]
    pub id: String,
    pub name: String,
    pub section: String,
}

// =====  工具箱消费 catalog 第二来源（应用侧自定义组件）=====

/// 是否应用侧注册的自定义组件 tag（双通道：B 通道 Rust 组件 / A 通道 DSL 模板）。
///
/// 判据唯一来自 [`catalog::entry`]——它已把内置静态表与运行期注册表合并，
/// 故设计器无需知道任何具体 tag 名、也不需要在 core 里加 match 臂。
pub fn is_custom_tag(tag: &str) -> bool {
    matches!(
        catalog::entry(tag).map(|e| e.source),
        Some(CatalogSource::CustomWidget) | Some(CatalogSource::DslTemplate)
    )
}

/// catalog 第二来源 → 工具箱追加项（排在内置 [`catalog::toolbox`] 之后，[`catalog::custom_entries`]
/// 已按主名排序且 A/B 同名只出 A 一条）。
///
/// 未 `describe_custom_widget` 登记属性表的自定义组件同样出现（只是形参条目为空），
/// 因为拖入画布生成使用处节点仍合法——空实参即渲染定义块默认形参。
pub fn custom_palette_items() -> Vec<PaletteItem> {
    catalog::custom_entries()
        .iter()
        .map(|e| {
            let label = match e.source {
                CatalogSource::CustomWidget => format!("🧩 {}（自定义 · Rust 组件）", e.tag),
                CatalogSource::DslTemplate => format!("🧩 {}（自定义 · DSL 模板）", e.tag),
                CatalogSource::Builtin => format!("🧩 {}（自定义）", e.tag),
            };
            PaletteItem::new(&label, &e.tag)
        })
        .collect()
}

/// 全量工具箱条目：catalog 派生内置段（按类别排列、中文显示名，零手写清单）+  自定义组件
/// （顺序恒为「内置在前、自定义在后」，供拖拽行索引与搜索过滤同源使用）。
pub fn palette_items() -> Vec<PaletteItem> {
    let mut items: Vec<PaletteItem> =
        catalog::toolbox().iter().map(|(tag, label)| PaletteItem::new(label, tag)).collect();
    items.extend(custom_palette_items());
    items
}

/// 关键字过滤（去首尾空白、大小写不敏感，命中显示名**或**英文标签）；空关键字 = 全表。
/// 保持 [`palette_items`] 原顺序不重排——拖拽入画走行索引，重排会让回退路径跳位。
pub fn palette_filtered(query: &str) -> Vec<PaletteItem> {
    let q = query.trim().to_lowercase();
    palette_items()
        .into_iter()
        .filter(|it| {
            q.is_empty() || it.value.to_lowercase().contains(&q) || it.tag.to_lowercase().contains(&q)
        })
        .collect()
}

/// 按标签取 catalog 默认属性、经框架 CST 生成**使用处**节点 DSL 原文（不带布局上下文）。
#[cfg(test)]
pub fn template_text(tag: &str) -> String {
    template_text_in_layout(tag, "")
}

/// 模板节点按**目标容器布局类型**自适应尺寸后的 DSL 原文（拖入某布局时「进去即贴合布局」）。
///
/// 默认属性/示例子件的权威在 [`catalog::template`]，序列化经**框架 CST**
/// （[`UiNode::set_attr_raw`] + [`UiNode::to_styled`]）；此处只保留「按落点容器交叉轴拉伸尺寸」
/// 这条应用侧交互编排规则：
/// - 纵向系容器（`VLayout` / `ScrollView` / `Splitter`）：子件 `width: match_parent`（撑满整行宽）；
/// - 横向布局 `HLayout`：子件 `height: match_parent`（撑满整列高）；
/// - 其余（`GridLayout` / `BoxLayout` / 空串=画布根无上下文）：保留 catalog 默认定尺，不强行拉伸。
#[allow(dead_code)] // 无落点兼容入口（测试与后续无坐标模板调用），拖入画布现走 placed 版
pub fn template_text_in_layout(tag: &str, parent_tag: &str) -> String {
    template_text_in_layout_placed(tag, parent_tag, None)
}

/// [`template_text_in_layout`] 的**落点定位版**：拖入 `FloatLayout` 时额外把落点坐标写成
/// `x`/`y` px（相对父容器），新件一落地就在松手处而不再叠在左上角；其余布局忽略 `pos`。
pub fn template_text_in_layout_placed(tag: &str, parent_tag: &str, pos: Option<(u32, u32)>) -> String {
    let main = catalog::canonical(tag);
    let mut node = if let Some(spec) = catalog::template(main) {
        build_node(main, spec.props, spec.children)
    } else if is_custom_tag(tag) {
        // 第二来源：拖入即生成使用处节点，只自带定尺——catalog 仅有形参名表、无默认值，
        // 不臆造属性字面量（B 通道工厂自读几何，无尺寸会零尺寸看不见；A 通道空实参即渲染定义块默认形参）。
        build_node(tag, &[("width", "200px"), ("height", "60px")], &[])
    } else {
        // 兜底：未知/未登记 tag 给空属性节点（合法性交画布 CST 解析把关）。
        build_node(main, &[], &[])
    };
    match parent_tag {
        "VLayout" | "ScrollView" | "Splitter" => node.set_attr_raw("width", "match_parent"),
        "HLayout" => node.set_attr_raw("height", "match_parent"),
        "FloatLayout" => {
            if let Some((x, y)) = pos {
                node.set_attr_raw("x", &format!("{x}px"));
                node.set_attr_raw("y", &format!("{y}px"));
            }
        }
        _ => {}
    }
    node.to_styled(0)
}

/// 由 catalog 模板数据构建一个框架 CST 节点：根 tag + 默认属性 + 示例子件（各含自身默认属性）。
fn build_node(tag: &str, props: &[(&str, &str)], children: &[catalog::TemplateChild]) -> UiNode {
    let mut node = parse_node(tag);
    for (k, v) in props {
        node.set_attr_raw(k, v);
    }
    for c in children {
        let mut cn = parse_node(c.tag);
        for (k, v) in c.props {
            cn.set_attr_raw(k, v);
        }
        node.insert_child(node.child_count(), cn);
    }
    node
}

/// 解析一个空壳 `Tag { }` 为框架 CST 单节点（供 [`UiNode::set_attr_raw`] 逐条填属性）。
///
/// tag 恒为标识符（工具箱主名或自定义组件名），解析必得单根；万一为空则回退一个 `Label` 空壳，
/// 避免 unwrap panic（调用侧随后会用真实 tag 覆盖不了 tag 名，但该分支实际不达）。
fn parse_node(tag: &str) -> UiNode {
    let doc = UiDocument::parse(&format!("{tag} {{\n}}\n"));
    match doc.roots.into_iter().next() {
        Some(n) => n,
        None => UiDocument::parse("Label {\n}\n").roots.into_iter().next().expect("空 Label 骨架必可解析"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 拖入布局时子件尺寸按**目标容器类型**自适应（交叉轴撑满），其余保留 catalog 默认定尺：
    /// - 纵向系（VLayout/ScrollView/Splitter）→ `width: match_parent`（高保留模板定尺）；
    /// - HLayout → `height: match_parent`（宽保留模板定尺）；
    /// - 其余（GridLayout/空串=画布根）→ 不拉伸，与无上下文模板一致。
    #[test]
    fn template_text_in_layout_adapts_size_to_container() {
        let in_v = template_text_in_layout("Button", "VLayout");
        assert!(in_v.starts_with("Button {"), "使用处节点应以 tag 开头: {in_v}");
        assert!(in_v.contains("width: match_parent"), "VLayout 子件应撑满整行宽: {in_v}");
        assert!(in_v.contains("height: 40px"), "VLayout 子件高应保留模板定尺: {in_v}");
        let in_h = template_text_in_layout("Button", "HLayout");
        assert!(in_h.contains("height: match_parent"), "HLayout 子件应撑满整列高: {in_h}");
        assert!(in_h.contains("width: 120px"), "HLayout 子件宽应保留模板定尺: {in_h}");
        let in_grid = template_text_in_layout("Button", "GridLayout");
        assert!(in_grid.contains("width: 120px") && !in_grid.contains("match_parent"), "网格子件不应被拉伸: {in_grid}");
        assert_eq!(template_text("Button"), in_grid, "空上下文 template_text 应等同不受控");
    }

    /// 拖入 FloatLayout 时按落点写 x/y px（新件落在松手处）；无落点/其他容器不写。
    #[test]
    fn template_text_in_layout_placed_writes_xy_only_for_float_layout() {
        let placed = template_text_in_layout_placed("Button", "FloatLayout", Some((36, 48)));
        assert!(placed.contains("x: 36px"), "{placed}");
        assert!(placed.contains("y: 48px"), "{placed}");
        assert!(placed.contains("width: 120px"), "FloatLayout 不应被拉伸: {placed}");
        // 无落点：不额外写 x/y
        let no_pos = template_text_in_layout_placed("Button", "FloatLayout", None);
        assert!(!no_pos.contains("x: 36px"), "{no_pos}");
        // 顺序布局容器忽略落点位置
        let in_v = template_text_in_layout_placed("Button", "VLayout", Some((36, 48)));
        assert!(!in_v.contains("x: 36px"), "VLayout 子件位置归布局器，不应写 x: {in_v}");
    }

    /// catalog 工具箱每个组件都应经框架 CST 渲染出「单根可解析、含默认属性」的模板 DSL
    /// （拖入画布后预览可见；替代旧 `every_palette_tag_has_visible_template`）。
    #[test]
    fn every_toolbox_tag_renders_parsable_template() {
        for (tag, _) in catalog::toolbox() {
            let text = template_text(tag);
            let doc = UiDocument::parse(&text);
            assert_eq!(doc.root_count(), 1, "{tag} 模板应单根可解析: {text}");
            assert_eq!(doc.roots[0].tag_name(), catalog::canonical(tag), "{tag} 模板 tag 不符");
            assert!(!doc.roots[0].attrs().is_empty(), "{tag} 模板无属性、插入后可能不可见: {text}");
        }
    }

    /// 容器类模板应带示例子件，且经框架 CST `to_styled` 写回**幂等（diff-free）**——
    /// 证明 designer 不再持有第二套序列化器，产出恒过框架无损规范化路径。
    #[test]
    fn container_template_seeds_children_and_roundtrips() {
        let text = template_text("VLayout");
        assert!(text.contains("Label"), "VLayout 模板应含示例子件: {text}");
        let once = UiDocument::parse(&text).to_styled();
        assert_eq!(UiDocument::parse(&once).to_styled(), once, "模板写回应 diff-free 幂等");
    }
}
