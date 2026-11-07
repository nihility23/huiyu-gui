# Cascader 级联选择器

## 概述

点击输入框弹出多列级联面板（Overlay 悬浮层）：每一列展示一层选项，点击含 `children` 的项展开下一列，点击叶子项确认选择并收起，输入框显示「省 / 市 / 区」样式的路径文本。选中叶子收起时派发 `@change`（value=各层 value 以 `/` 连接）。

## 基本用法

```xml
<Cascader width="240px" height="36px" placeholder="请选择地区" options="{{cascade_data}}" @change="on_cascader_change"/>
```

初始选中路径：

```xml
<Cascader value="1/11/113" width="240px" height="36px" options="{{cascade_data}}"/>
```

## 属性

| 属性 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `options` | 数据绑定 `{{field}}` | 空 | 级联数据（`Vec<T>`，T 经 `children` 属性递归级联，见下） |
| `placeholder` | String | `请选择` | 未选择时输入框占位文本 |
| `value` | String | — | 初始选中路径，各层以 `/` 连接，按节点 **value（即 key）或 label** 匹配；数据绑定晚于属性到达时自动挂起、数据就绪后应用 |
| `width` / `height` | Length | — | 输入框尺寸（推荐 240×36 左右） |

## 数据绑定（children 递归级联）

数据结构与 Tree 数据绑定同构：`#[key]` 字段作为节点 value，`name`/`label`/`title` 字段作为显示文本，`children: Vec<Self>` 递归承载子级：

```rust
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct AcCascadeData {
    #[key]
    pub id: u64,
    pub name: String,
    pub children: Vec<AcCascadeData>,
}
```

视图字段 `pub cascade_data: Vec<AcCascadeData>` 即被 `options: {{cascade_data}}` 绑定。同步链：
`sync_view_data` → `get_field_as_any_vec` → `set_cascader_data`（List 匹配失败后、Tree 尝试前），
内部经 `TreeItemData::display_value/key/children()` 递归转换为 `CascaderNode { label, value, children }`。
分支深度可以不一致：面板列数取整棵树的**最大深度**，浅分支的末列项即叶子（点击直接选中）。

> 运行期在定时器 tick / 后台线程里改动 `cascade_data` **不会**自动回推（`sync_view_data` 只被视图注册、
> 点击派发、`update_region` 与**低频回调任务的收尾**调用，滚动/指针类高频事件被排除），需显式调一次
> `global_api::request_data_sync(view_id)`，见 [WidgetFactory · 数据绑定同步](widget_factory.md)。

## 事件

| 事件 | 触发时机 | value |
|------|----------|-------|
| `@change` | 点击**叶子项**确认选择并收起时 | 各层节点 value（=`#[key]` 字段，如 id）以 `/` 连接，如 `1/11/113` |

点面板外收起、再点输入框收起均不派发（不改变已选值）。

## 面板布局（Overlay，屏幕坐标）

- 单列宽 140px、行高 32px、内边距 6px；面板整体尺寸按**数据形状固定**：
  宽 = 树最大深度 × 列宽，高 = 全树最大子列表行数（上限 12 行）× 行高
- 每列：行悬停浅灰 `rgb(245,246,248)`、当前选中列项浅蓝 `rgb(230,244,255)` + 蓝字 `rgb(22,119,255)`；
  非叶子项右侧绘制 `>` 箭头；列间 1px 垂直分隔线；面板白底圆角 6
- 输入框：占位符灰字 / 已选路径文本（超宽截断加 `…`）+ 右侧 `⌄` 箭头；hover/展开态边框高亮

## 交互说明

- 点击输入框开合面板；展开期间点击非叶子项截断后续列并展开下一列（仅重绘 Overlay，不重注册）
- 点击面板外区域收起（保留原选择）；位于 ScrollView 内部时滚动即收起
- ScrollView 接线：`is_interactive_tag` 含 Cascader，点击/悬停经内容派发路径转发，
  `scroll_offset` 由容器写入用于屏幕/内容坐标换算；Overlay 经 `InnerSelectOverlayReq` 冒泡注册

## 实现要点

- 组件：`huiyu-gui-core/src/component/widget/cascader.rs`（`CascaderNode`/`CascVisual`/`CascaderClickAction`）
- 面板尺寸由数据形状决定且展开期间选择不改变 bounds → Overlay **注册一次全程免重注册**；
  列数据/选中/悬停状态经 `Arc<Mutex<CascVisual>>` 与 render_fn 共享，变化仅需 `overlay_dirty` 重绘
- registry `set_cascader_data`/`set_cascader_nodes`/`get_all_cascader_data` 支持顶层、
  TabControl 与 ScrollView 内部缓存穿透；resize 重建后按 `(nodes, confirmed)` 快照回注恢复
- 点击处理返回 `CascaderClickAction::{Ignored, Keep, Open, Close}`，调用方（registry / ScrollView）据此注册/注销 Overlay 并派发 `@change`

## 相关组件

- [Select 选择器](select.md)
- [TreeSelect 下拉树选择](tree_select.md)
- [Tree 树形控件](tree.md)
