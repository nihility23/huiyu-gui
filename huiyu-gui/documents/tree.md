# Tree 树形控件

## 概述

树形控件（Tree）用清晰的层级结构展示信息，可展开或折叠，并支持复选框勾选。节点数据由 Rust 模型字段绑定（递归 `children` 结构）。

## 代码演示

### 基础用法

```qml
Tree {
    width: match_parent
    height: 220px
    row-height: 28px
    indent-width: 20px
    data: {{tree_data}}          # 绑定树节点 Vec
    @click: "click_tree_item"
}
```

```rust
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTreeData {
    #[key] pub id: u64,          // #[key] 标记节点唯一键
    pub name: String,
    pub children: Vec<ZooTreeData>,
}

#[callback]
async fn click_tree_item(&mut self, key: Value, item_value: value::ItemValue<ZooTreeData>) {
    info!("key={:?} value={:?}", key, item_value.as_struct());
}
```

### 带复选框

```qml
Tree {
    width: match_parent
    height: 220px
    checkable: true
    data: {{tree_data}}
    @click: "click_tree_item"
}
```

### 自定义节点模板

通过 `TreeItemLayout` 子节点声明节点行布局，模板内用 `$字段` 引用当前节点。

```qml
Tree {
    data: {{tree_data}}
    TreeItemLayout {
        HLayout {
            height: 28px
            Label { text: $name }
        }
    }
}
```

## Tree Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| data | 树节点数据（含 `children` 递归字段，`#[key]` 标记唯一键） | — | — | — |
| checkable | 节点是否显示复选框 | boolean | true / false | false |
| row-height | 节点行高 | number (px) | — | — |
| indent-width | 每级缩进宽度 | number (px) | — | — |
| background-color | 背景色 | string | 颜色值 | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| :hover 块 | 节点悬停背景（background-color） | — | 颜色值 | 主题色 |

## Tree Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击某个节点时 | `event.item_index` = 可见行号；`event.item_data` = 该节点 `#[key]` 值；`event.item_data_any` 可 downcast 为节点数据结构体 |
| 节点模板内组件的 @click | 节点内带 handler 的交互组件被点击时 | 额外派发一个 @click，`event.value` = 子组件 handler 名，并携带同样的 `item_index` / `item_data` |

::: warning 注意
展开/折叠箭头触发的节点折叠**不派发**事件（仅改变可见行并触发重绘）；`@click` 只在点击到具体节点行时产生。
:::

## 相关组件

- [List 列表](list.md)
- [Collapse 折叠面板](collapse.md)
- [Checkbox 多选框](checkbox.md)
