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
