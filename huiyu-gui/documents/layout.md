# Layout 布局框架

## 概述

`Layout` 是 huiyu-gui 的**内部布局框架**（模块路径 `huiyu_gui_core::component::layout`），定义了一套以「测量 → 布局 → 绘制」为核心的布局抽象：`Layout` 枚举聚合各类具体布局，`LayoutNode` 组成布局树，`LayoutBase` 承载通用布局属性，`LayoutMode` 描述测量约束，`Drawable` trait 规定绘制生命周期。

> 该模块目前处于**框架搭建 / 未完全实现**阶段：仅 `LinearLayout` 提供了构造函数与链式设置方法，其 `measure` 返回空 `Size{}`、`layout`/`draw` 为 `todo!()`；其余具体布局（Relative/Grid/Absolute/Constraint/Frame）仅为数据结构定义，尚无行为实现，`LayoutNode::None` 作为占位根节点在 `app.rs` / `window.rs` 中被引用。

::: warning 注意
面向 `.ui` DSL 的**实际布局容器**是 `VLayout` / `HLayout` / `BoxLayout`（源码位于 `component/widget/layout.rs`，排列算法在 `huiyu-gui-ui` 的布局计算引擎中实现），其用法请见 [Container 布局容器](container.md)。本页描述的是 `component/layout/` 这套底层布局类型体系，二者不是同一组概念。
:::

## 代码演示

```rust
use huiyu_gui_core::component::layout::layout_base::{Layout, LayoutBase, LayoutNode};
use huiyu_gui_core::component::layout::linear_layout::LinearLayout;
use huiyu_gui_ui::style::orientation::Orientation;

// 构建一个垂直线性布局（仅数据结构层面的组装）
let mut layout = LinearLayout::new()
    .set_orientation(Orientation::Vertical)
    .set_layout(LayoutBase::default());

layout.layout_nodes.push(LayoutNode::None); // 占位节点

// 包装进 Layout 枚举
let l = Layout::LinearLayout(layout);
```

## 核心类型

### Layout（布局枚举）

| 变体 | 内部类型 | 说明 |
|------|----------|------|
| `LinearLayout` | `LinearLayout` | 线性布局（水平/垂直排列） |
| `RelativeLayout` | `RelativeLayout` | 相对布局（相对父容器/兄弟定位） |
| `GridLayout` | `GridLayout` | 网格布局（行列单元） |
| `AbsoluteLayout` | `AbsoluteLayout` | 绝对布局（绝对坐标定位） |
| `ConstraintLayout` | `ConstraintLayout` | 约束布局（约束关系定位） |

::: warning 注意
`FrameLayout`（帧布局）在 `frame_layout.rs` 中定义，但**未纳入 `Layout` 枚举**，当前无法通过 `Layout` 分发。
:::

### LayoutNode（布局树节点）

| 变体 | 载荷 | 说明 |
|------|------|------|
| `Layout` | `Layout` | 子布局节点 |
| `Widget` | `Box<dyn WidgetBase>` | 控件节点（动态分发） |
| `None` | — | 空占位符 |

### LayoutBase（通用布局属性）

所有具体布局共有的基础属性，均可为 `None`，实现 `Default`。

| 字段 | 说明 | 类型 | 默认 |
|------|------|------|------|
| `size` | 尺寸（宽高） | `Option<Size>` | `None` |
| `padding` | 内边距 | `Option<Padding>` | `None` |
| `margin` | 外边距 | `Option<Margin>` | `None` |
| `gravity` | 内容在可用空间内的对齐方式 | `Option<Gravity>` | `None` |
| `layout_gravity` | 在父布局中的对齐方式 | `Option<Gravity>` | `None` |
| `weight` | 剩余空间分配权重 | `Option<i32>` | `None` |
| `min_size` | 最小尺寸限制 | `Option<Size>` | `None` |
| `max_size` | 最大尺寸限制 | `Option<Size>` | `None` |

### LayoutMode（测量约束模式）

| 变体 | 说明 |
|------|------|
| `Exactly(u32)` | 精确模式：必须使用指定尺寸 |
| `AtMost(u32)` | 至多模式：不超过指定尺寸 |
| `None` | 无限制：按需自选尺寸 |

### Drawable（绘制生命周期 trait）

| 方法 | 说明 | 返回 |
|------|------|------|
| `measure(width_mode, height_mode)` | 测量阶段，按约束模式计算尺寸 | `Size` |
| `layout()` | 布局阶段，确定位置 | `Position` |
| `draw()` | 绘制阶段，渲染到屏幕 | — |

## 具体布局

### LinearLayout（已提供构造与设置）

字段：`layout_base: LayoutBase`、`orientation: Orientation`、`layout_nodes: Vec<LayoutNode>`。

| 方法 | 说明 |
|------|------|
| `new()` | 新建（`orientation = Horizontal`） |
| `new_vertical_layout()` | 新建垂直布局（`Vertical`） |
| `new_horizontal_layout()` | 新建水平布局 —— **当前源码实际写入的是 `Vertical`，与命名不符** |
| `set_orientation(orientation)` | 设置方向（链式，返回 `Self`） |
| `set_layout(layout_base)` | 设置基础属性（链式，返回 `Self`） |

`Drawable` 实现尚未完成：`measure` 直接返回空 `Size{}`，`layout` 与 `draw` 为 `todo!()`。

### Orientation（方向枚举）

`Horizontal`（默认）/ `Vertical` / `None`。`From<&str>` 解析：`"Horizontal" → Horizontal`、`"vertical" → Vertical`、其余 → `None`（注意大小写不对称）。

### RelativeLayout / ConstraintLayout

仅含 `layout_base: LayoutBase` 字段，无构造或行为方法（占位定义）。

### GridLayout

字段：`layout_base`、`rows: usize`、`cols: usize`、`components: Vec<LayoutNode>`。无方法实现。

### AbsoluteLayout

字段：`layout_base`、`position: winit::dpi::Position`。无方法实现。

### FrameLayout

字段：`layout_base`、私有 `layout_vec: Vec<Layout>`（子项堆叠，后加入者覆盖）。无方法实现，且未纳入 `Layout` 枚举。

::: warning 注意
- 本页所列类型除 `LinearLayout` 的构造/设置方法外，均**未接入 DSL 解析与渲染管线**，`app.rs` / `window.rs` 中仅使用 `LayoutNode::None` 作为占位根节点。
- 若需在 `.ui` 中排布组件，请使用 [Container 布局容器](container.md) 描述的 `VLayout` / `HLayout` / `BoxLayout`。
:::

## 相关组件

- [Container 布局容器](container.md)
- [ScrollView 滚动容器](scrollview.md)
- [Border 边框](border.md)
