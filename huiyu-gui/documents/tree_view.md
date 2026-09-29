# TreeView 树形控件

## 概述

树形控件（TreeView / TreeNode）以缩进层级展示可展开/折叠的树状数据。每个节点（`TreeNode`）携带文本标签、可选图标字符、展开状态与子节点列表。TreeView 负责按可见节点顺序逐行渲染：含子节点的项显示 `▼`（展开）或 `▶`（折叠）三角图标，叶子节点显示缩进占位；获得焦点时绘制 2px 蓝色边框。

::: warning 注意
TreeView **不是 DSL 组件**，无法在 `.ui` 文件中通过标签声明，只能通过 Rust API 手动构建、渲染并驱动点击逻辑。
:::

## 代码演示

```rust
use huiyu_gui_core::component::widget::tree_view::{TreeNode, TreeView};

// 1. 构建节点树
let mut root = TreeNode::new("根目录");
root.add_child(TreeNode::new("src").with_icon('📁'));
root.add_child(
    TreeNode::new("documents")
        .with_icon('📁')
);
root.expand();

// 2. 创建 TreeView 并挂载根节点
let mut tree = TreeView::new(20.0, 20.0, 300.0, 400.0);
tree.add_root(root);

// 3. 处理点击，返回被选中节点的路径（如 [0, 1]）
if let Some(path) = tree.handle_click(mx, my) {
    // 点击三角图标区域时可切换展开状态
    tree.toggle_node(&path);
}

// 4. 渲染
tree.render(render);
```

## TreeNode API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(label)` | 创建文本节点（默认折叠、无图标、无子节点） | `TreeNode` |
| `with_icon(icon)` | 设置图标字符（链式调用） | `TreeNode` |
| `add_child(child)` | 追加子节点 | — |
| `expand()` | 展开该节点 | — |
| `collapse()` | 折叠该节点 | — |
| `toggle()` | 切换展开/折叠 | — |

## TreeView 字段

| 字段 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `x` / `y` | 组件左上角坐标 | f32 | 由 `new` 传入 |
| `width` / `height` | 组件宽高 | f32 | 由 `new` 传入 |
| `root_nodes` | 根节点列表 | `Vec<TreeNode>` | `[]` |
| `scroll_offset` | 纵向滚动偏移 | f32 | `0.0` |
| `indent_width` | 每层缩进宽度（px） | f32 | `20.0` |
| `row_height` | 每行高度（px） | f32 | `25.0` |
| `is_focused` | 是否获得焦点（绘制蓝框） | bool | `false` |

## TreeView API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建空树 | `TreeView` |
| `add_root(node)` | 追加一个根节点 | — |
| `handle_click(mx, my)` | 点击命中可见行，记录并返回该节点路径；越界或未命中返回 `None` | `Option<Vec<usize>>` |
| `toggle_node(path)` | 按路径切换节点展开状态 | — |
| `clear()` | 清空所有根节点与选中状态 | — |
| `render(render)` | 渲染背景、边框、可见节点与焦点框 | — |

::: warning 注意
- 节点路径 `Vec<usize>` 表示从根到该节点的子索引序列，例如 `[0, 1]` 为第 0 个根节点的第 1 个子节点。
- 只有展开（`is_expanded == true`）的节点的子节点才计入可见行，折叠节点仅占一行。
- `handle_click` 依据 `row_height` 与 `scroll_offset` 计算命中行，仅返回路径；**是否切换展开由调用方决定**（如点击三角图标区时调用 `toggle_node`）。
- 配色为内置深色方案：背景 `rgb(45,45,50)`、边框 `rgb(80,80,90)`、文本 `rgb(220,220,220)`、图标 `rgb(150,150,150)`、焦点框 `rgb(100,150,250)`，暂不支持通过属性自定义。
:::

## 相关组件

- [Table 表格](table.md)
- [List 列表](list.md)
- [ScrollView 滚动容器](scrollview.md)
