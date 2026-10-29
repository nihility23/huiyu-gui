//! M9·B1 画布命中反查（**无头可验**的几何/索引逻辑层）。
//!
//! 设计器画布预览把被编辑的 `.ui` 经「CST 子树 → 求值树 → 既有布局/构建管线」渲染出来，
//! 每个渲染出的 widget 带 `id`（[`crate::tree::locate::LayoutResult`] 树即其几何）。用户在画布
//! 上点击/悬停一个坐标，需要**反查回 A1 CST 的哪个节点**（Roadmap M9·B1「点击命中经 registry
//! 反查 A1 CST 节点」）。
//!
//! 本模块只做**纯逻辑**、可完整无头验证的两件事，绝不触碰渲染：
//! 1. **几何命中**：给定布局树与点坐标，按绘制序（后绘制的兄弟/更深的子节点在上）返回命中的
//!    最顶层 widget `id`；
//! 2. **id ↔ CST 路径双向索引**：登记「某 widget `id` 源于 CST 路径 `Vec<usize>`」，命中后由
//!    `id` 反查出 CST 路径，供上层用 [`crate::tree::ast::UiDocument::node_at`] 定位节点。
//!
//! CST 节点 ↔ widget `id` 的**对应关系由装配方（designer）在建树时登记**（本模块不猜、不依赖
//! core，保持 ui→无 core 的依赖方向）；视觉高亮/交互仍属实机验收项。

use std::collections::HashMap;

use super::ast::{UiDocument, UiNode};
use super::locate::{locate_with_size, LayoutResult};
use super::tokenizer::{parse_layout, Component};

/// 点 `(px, py)` 是否落在矩形 `[x, x+width) × [y, y+height)` 内（左上含、右下不含，避免共边双命中）。
pub fn rect_contains(rect: &LayoutResult, px: f32, py: f32) -> bool {
    px >= rect.x && px < rect.x + rect.width && py >= rect.y && py < rect.y + rect.height
}

/// 在**单棵**布局子树中做点命中：命中则优先返回更深的子节点（子件绘制于父之上）；
/// 同层多子命中时，后声明者（绘制在上）优先。返回命中的最顶层 `id`。
pub fn hit_node(node: &LayoutResult, px: f32, py: f32) -> Option<u64> {
    if !rect_contains(node, px, py) {
        return None;
    }
    // 逆序遍历子节点：后绘制的兄弟优先。
    for c in node.children.iter().rev() {
        if let Some(id) = hit_node(c, px, py) {
            return Some(id);
        }
    }
    Some(node.id)
}

/// 在多棵布局根中做点命中（后声明的根在上）。返回命中的最顶层 `id`。
pub fn hit_test(roots: &[LayoutResult], px: f32, py: f32) -> Option<u64> {
    for r in roots.iter().rev() {
        if let Some(id) = hit_node(r, px, py) {
            return Some(id);
        }
    }
    None
}

/// widget `id` ↔ CST 节点路径（`Vec<usize>`：根索引 + 逐层子索引，对齐
/// [`UiDocument::node_at`]）的双向索引 + 几何命中入口。
#[derive(Debug, Default, Clone)]
pub struct HitMap {
    path_of: HashMap<u64, Vec<usize>>,
    id_of: HashMap<Vec<usize>, u64>,
}

impl HitMap {
    pub fn new() -> HitMap {
        HitMap::default()
    }

    /// 登记一个 widget `id` 源于 CST 路径。重复登记以最后一次为准（幂等覆盖）。
    pub fn register(&mut self, id: u64, path: &[usize]) {
        let path = path.to_vec();
        self.id_of.insert(path.clone(), id);
        self.path_of.insert(id, path);
    }

    /// 解除某 `id` 的双向登记。
    pub fn unregister(&mut self, id: u64) {
        if let Some(path) = self.path_of.remove(&id) {
            self.id_of.remove(&path);
        }
    }

    /// 由 widget `id` 反查 CST 路径。
    pub fn path_for(&self, id: u64) -> Option<&[usize]> {
        self.path_of.get(&id).map(|v| v.as_slice())
    }

    /// 由 CST 路径正查 widget `id`。
    pub fn id_for(&self, path: &[usize]) -> Option<u64> {
        self.id_of.get(path).copied()
    }

    /// 登记的映射条数。
    pub fn len(&self) -> usize {
        self.path_of.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.path_of.is_empty()
    }

    /// **命中反查**：对布局树做点命中得到 `id`，再经索引反查出 CST 路径。
    /// 命中了 widget 但未登记映射（如纯装饰层）时返回 `None`（`Some(id)` 丢失，交由上层回退处理）。
    pub fn hit_path(&self, roots: &[LayoutResult], px: f32, py: f32) -> Option<Vec<usize>> {
        let id = hit_test(roots, px, py)?;
        self.path_of.get(&id).cloned()
    }
}

/// 遍历 CST，用装配方提供的 `id_of`（按节点给出其渲染 widget `id`，`None` 表示该节点未渲染）
/// 构建 [`HitMap`]。路径以 [`UiDocument`] 的根索引 + 子索引序列寻址，与 `node_at` 对齐。
pub fn build_hitmap(doc: &UiDocument, id_of: &dyn Fn(&UiNode) -> Option<u64>) -> HitMap {
    let mut map = HitMap::new();
    for (ri, root) in doc.roots.iter().enumerate() {
        let mut path = vec![ri];
        walk(root, &mut path, id_of, &mut map);
    }
    map
}

/// 深度优先遍历 CST 子树，边维护路径（逐层子索引）边登记有 `id` 的节点。
fn walk(
    node: &UiNode,
    path: &mut Vec<usize>,
    id_of: &dyn Fn(&UiNode) -> Option<u64>,
    map: &mut HitMap,
) {
    if let Some(id) = id_of(node) {
        map.register(id, path);
    }
    let children = node.children();
    for (ci, child) in children.iter().enumerate() {
        path.push(ci);
        walk(child, path, id_of, map);
        path.pop();
    }
}

/// 由 `.ui` 片段文本直接构建「布局树 + 真实 id 命中索引」——**designer 画布点击选中的框架侧内核**。
///
/// 与 [`build_hitmap`]（按既有 CST + 外派 `id_of` 登记，用于合成 id 的无头测试）互补：本函数把片段
/// [`parse_layout`] → [`locate_with_size`]，沿 **Component 树的文档顺序**（根索引 `ri` + 逐层子索引
/// `ci`，与 [`UiDocument::node_at`] 寻址一致）为每个节点登记其**运行期真实 widget `id`**（即
/// [`Component::id`]，由全局计数器按解析创建顺序自增分配，渲染与命中测试皆用此 id）。由此 designer
/// 无需猜测「CST 节点 ↔ widget id」对应，即可以 [`HitMap::hit_path`] 把点击坐标反查回 CST 路径。
///
/// 坐标基准：返回的 [`LayoutResult`] 树位于**片段自身坐标系**（根容器左上角为原点）。designer 注入
/// 预览后须先把覆盖层/窗口点击坐标平移进该坐标系（preview 的屏幕原点与 ScrollView 滚动偏移属实机
/// 运行期几何），再喂 [`HitMap::hit_path`]。`hidden`/浮层子树在 `locate` 中不产几何，其 id 虽登记但
/// 永不命中（无害）。
pub fn build_hitmap_from_fragment(src: &str, width: u32, height: u32) -> (Vec<LayoutResult>, HitMap) {
    let components = parse_layout(src);
    let layouts = locate_with_size(&components, width, height);
    let mut map = HitMap::new();
    for (ri, comp) in components.iter().enumerate() {
        let mut path = vec![ri];
        register_component(comp, &mut path, &mut map);
    }
    (layouts, map)
}

/// 沿 Component 树预序登记 `id ↔ 路径`（子索引递增、回溯）。
fn register_component(comp: &Component, path: &mut Vec<usize>, map: &mut HitMap) {
    map.register(comp.id, path);
    for (ci, child) in comp.children.iter().enumerate() {
        path.push(ci);
        register_component(child, path, map);
        path.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::ast::UiDocument;

    fn rect(id: u64, x: f32, y: f32, w: f32, h: f32, children: Vec<LayoutResult>) -> LayoutResult {
        LayoutResult { id, name: format!("w{id}"), x, y, width: w, height: h, children }
    }

    #[test]
    fn point_inside_bounds_are_half_open() {
        let r = rect(1, 0.0, 0.0, 100.0, 50.0, vec![]);
        assert!(rect_contains(&r, 0.0, 0.0));
        assert!(rect_contains(&r, 99.9, 49.9));
        // 右下共边不算命中，避免相邻矩形双命中。
        assert!(!rect_contains(&r, 100.0, 25.0));
        assert!(!rect_contains(&r, 50.0, 50.0));
        assert!(!rect_contains(&r, -0.1, 10.0));
    }

    #[test]
    fn nested_child_wins_over_parent() {
        // 父 (0,0,200,200) 内嵌子 (50,50,50,50)。
        let child = rect(2, 50.0, 50.0, 50.0, 50.0, vec![]);
        let parent = rect(1, 0.0, 0.0, 200.0, 200.0, vec![child]);
        let roots = vec![parent];
        assert_eq!(hit_test(&roots, 60.0, 60.0), Some(2), "子区域应命中更深的子");
        assert_eq!(hit_test(&roots, 10.0, 10.0), Some(1), "仅父区域命中父");
        assert_eq!(hit_test(&roots, 300.0, 300.0), None, "外部无命中");
    }

    #[test]
    fn later_sibling_paints_on_top() {
        // 两个重叠子：先 a(id=2) 后 b(id=3)，重叠区应命中后绘制的 b。
        let a = rect(2, 0.0, 0.0, 100.0, 100.0, vec![]);
        let b = rect(3, 50.0, 50.0, 100.0, 100.0, vec![]);
        let root = rect(1, 0.0, 0.0, 200.0, 200.0, vec![a, b]);
        let roots = vec![root];
        assert_eq!(hit_test(&roots, 60.0, 60.0), Some(3), "重叠区后声明者在上");
        assert_eq!(hit_test(&roots, 10.0, 10.0), Some(2), "非重叠区命中先声明的 a");
    }

    #[test]
    fn hitmap_bidirectional_lookup_and_reverse_from_point() {
        let mut map = HitMap::new();
        map.register(2, &[0, 1]);
        map.register(3, &[0, 1, 0]);
        assert_eq!(map.path_for(3), Some(&[0usize, 1, 0][..]));
        assert_eq!(map.id_for(&[0, 1]), Some(2));
        assert_eq!(map.len(), 2);

        let child_of_child = rect(3, 60.0, 60.0, 20.0, 20.0, vec![]);
        let child = rect(2, 50.0, 50.0, 50.0, 50.0, vec![child_of_child]);
        let root = rect(1, 0.0, 0.0, 200.0, 200.0, vec![child]);
        let roots = vec![root];

        // 点 (65,65) 命中最深的 id=3 → 反查 CST 路径 [0,1,0]。
        assert_eq!(map.hit_path(&roots, 65.0, 65.0), Some(vec![0, 1, 0]));
        // 点仅命中未登记映射的父 id=1 → 反查失败返回 None（上层回退处理）。
        assert_eq!(map.hit_path(&roots, 10.0, 10.0), None);
    }

    #[test]
    fn unregister_clears_both_directions() {
        let mut map = HitMap::new();
        map.register(5, &[1, 2]);
        assert_eq!(map.id_for(&[1, 2]), Some(5));
        map.unregister(5);
        assert_eq!(map.id_for(&[1, 2]), None);
        assert_eq!(map.path_for(5), None);
        assert!(map.is_empty());
    }

    #[test]
    fn build_hitmap_walks_cst_paths() {
        // CST：VLayout 下 Label(子0) / Button(子1)，Button 内有 Image(子0)。
        let src = "VLayout {\n    Label { text: \"a\" }\n    Button {\n        Image { src: \"x\" }\n    }\n}\n";
        let doc = UiDocument::parse(src);
        // 装配方按 tag 指派 id（示意：用 tag 首字节作稳定 id）。
        let id_of = |n: &UiNode| -> Option<u64> {
            Some(match n.tag_name() {
                "VLayout" => 1,
                "Label" => 2,
                "Button" => 3,
                "Image" => 4,
                _ => return None,
            })
        };
        let map = build_hitmap(&doc, &id_of);
        assert_eq!(map.len(), 4, "四个节点均应登记");
        assert_eq!(map.path_for(1), Some(&[0usize][..]), "根 VLayout 路径 [0]");
        assert_eq!(map.path_for(2), Some(&[0usize, 0][..]), "Label 路径 [0,0]");
        assert_eq!(map.path_for(3), Some(&[0usize, 1][..]), "Button 路径 [0,1]");
        assert_eq!(map.path_for(4), Some(&[0usize, 1, 0][..]), "Image 路径 [0,1,0]");
        // 双向一致：由路径可正查回 id。
        assert_eq!(map.id_for(&[0, 1, 0]), Some(4));
        // 反查路径经 node_at 定位的节点 tag 应与登记时一致。
        let p = map.path_for(3).unwrap().to_vec();
        assert_eq!(doc.node_at(&p).unwrap().tag_name(), "Button");
    }

    #[test]
    fn build_hitmap_skips_unrendered() {
        let src = "Box {\n    Label { text: \"a\" }\n}\n";
        let doc = UiDocument::parse(src);
        // 只给 Label 指派 id，Box 未渲染（返回 None）。
        let map = build_hitmap(&doc, &|n: &UiNode| if n.tag_name() == "Label" { Some(9) } else { None });
        assert_eq!(map.len(), 1);
        assert_eq!(map.path_for(9), Some(&[0usize, 0][..]));
    }

    #[test]
    fn build_from_fragment_registers_real_ids_and_hits() {
        // 单根 VLayout 包裹 + 两个子件（Label/Button）：验证 id↔路径按文档顺序对齐且可几何命中。
        let src = "VLayout { width: 800px height: 200px\n    Label { text: \"a\" width: 200px height: 40px }\n    Button { text: \"b\" width: 200px height: 40px }\n}\n";
        let (layouts, map) = build_hitmap_from_fragment(src, 800, 600);
        // VLayout + Label + Button 共 3 个节点，均应登记真实 Component.id。
        assert_eq!(map.len(), 3, "三个 Component 均应登记");
        assert!(!layouts.is_empty(), "应产出布局树");
        let wrapper = &layouts[0];
        assert_eq!(wrapper.children.len(), 2, "包裹层下两个子件");
        // 顶层第 1 个（Label）几何中心 → CST 路径 [0,0]；第 2 个（Button）→ [0,1]。
        let label = &wrapper.children[0];
        assert_eq!(
            map.hit_path(&layouts, label.x + label.width / 2.0, label.y + label.height / 2.0),
            Some(vec![0, 0]),
            "点标签中心反查到 [0,0]"
        );
        let button = &wrapper.children[1];
        assert_eq!(
            map.hit_path(&layouts, button.x + button.width / 2.0, button.y + button.height / 2.0),
            Some(vec![0, 1]),
            "点按钮中心反查到 [0,1]"
        );
        // 反查路径经 node_at 定位的 tag 应与登记时一致（双向对齐钉死）。
        let doc = UiDocument::parse(src);
        assert_eq!(doc.node_at(&[0, 1]).unwrap().tag_name(), "Button");
    }
}
