# TreeSelect 下拉树选择

## 概述

下拉树选择（TreeSelect）是**选择器 + 树**的复合组件：外观为一个带占位符的输入框，点击后在下方弹出**可勾选的树形面板**，勾选叶子节点作为选中值（多个以 `,` 连接回显在输入框内）。树数据结构与 [Tree](tree.md) / [Cascader](cascader.md) 完全同构，同一份模型字段可三端复用。

## 代码演示

```qml
Form {
    TreeSelect {
        width: 300px
        height: 36px
        placeholder: "请选择部门"
        data: {{dept_tree}}
        @change: "on_tree_select_change"
    }
}
```

```rust
// 树节点模型：与 Tree / Cascader 同构（#[key] id + name + children）
#[derive(SerializationField, Debug, Clone)]
pub struct AcTreeData {
    #[key]
    pub id: u64,
    pub name: String,
    pub children: Vec<AcTreeData>,
}

// @change 回调：event.value = 勾选叶子的 value 以 "," 连接
#[callback]
async fn on_tree_select_change(&mut self, event: &Event) {
    self.selected = event.value.clone().unwrap_or_default();
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/tree_select.ui`（启动中心「下拉树 TreeSelect」分类页，复用「树形控件 / 级联选择」同款 `dept_tree` 部门数据）。

## TreeSelect Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| placeholder | 未选中时的占位文字 | string | — | `请选择` |
| value | 初始选中集：叶子节点 value 以 `,` 连接的字符串；数据未到时挂起，待数据绑定后应用 | string | — | 空 |
| data | 树数据绑定（`{{field}}` 双向绑定模型字段），节点格式 `#[key] id + name + children` | binding | — | — |
| border-radius | 输入框圆角 | number (px) | — | 4 |
| width / height | 选择框尺寸 | number (px) | — | — |

节点 `value` 取模型的 `id` 字段（`#[key]` 标注字段），回显与 @change 均使用该值。
<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

## TreeSelect Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @change | 每次勾选变化（含父节点整子树全选/全不选） | `event.value` = 当前勾选叶子 value 以 `,` 连接 |

勾选变化时**面板保持展开**（多选场景连续操作）；点击面板外仅收起面板、不改值、不派发事件。

## 树面板行为

- 树数据到达后**默认展开全部父节点**。
- 父节点复选框 = 整子树全选 / 全不选；子树部分勾选时父节点显示**半选横杠**。
- 节点左侧箭头点击折叠 / 展开该分支（与复选框点击互不干扰）。
- 面板行高 28px、层级缩进 16px、复选框列宽 22px、面板最小宽 240px。
- 节点数超过 **10 行**时面板转固定高度，内部滚轮滚动。
- 数据刷新（`set_nodes`）时选中集按新数据裁剪，丢弃不存在的 value。

::: warning 注意
- 面板经 Overlay 弹出，声明在 ScrollView 内也可正常显示，但**滚动时面板不跟随**（点外即收起，通常无感）。
- `value` 仅接受叶子节点 value；声明非叶子 value 时不影响半选推导，回显只统计叶子。
- 组件实现 `BindableWidget`，选中文本可经绑定读取，但 DSL 暂未提供独立的回显绑定属性——建议以 `@change` 回调接收选中值。
:::

## 相关组件

- [Tree 树形控件](tree.md)
- [Cascader 级联选择](cascader.md)
- [Select 下拉选择](select.md)
- [Form 表单](form.md)
