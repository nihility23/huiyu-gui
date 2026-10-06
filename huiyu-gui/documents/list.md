# List 列表

## 概述

列表（List）以模板化的方式渲染一组数据。数据由 Rust 模型字段绑定，条目布局由 `ListItemLayout` 子模板定义，模板内可用 `$字段` 引用当前项字段、`$index` 引用序号。

## 代码演示

### 基础用法

```qml
List {
    width: match_parent
    height: 260px
    item-height: 40px
    data: {{data}}               # 绑定 Vec<ZooData>
    ListItemLayout {
        HLayout {
            height: 40px
            space: 8px
            Label { text: $index }
            Label { text: $name weight: 1 }
            Button { text: "View" @click: "click_list_item" }
        }
    }
}
```

```rust
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooData {
    pub id: u64,
    pub name: String,
}

#[callback]
async fn click_list_item(&mut self, index: usize, item_value: value::ItemValue<ZooData>) {
    info!("item {} = {:?}", index, item_value.as_struct());
}
```

### 静态条目数

不绑定数据时，可用 `item-count` 声明条目数量，配合模板渲染占位内容。

```qml
List {
    width: match_parent
    height: 200px
    item-count: 10
    ListItemLayout {
        Label { text: "Item" }
    }
}
```

## List Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| data | 数据集合（绑定 `Vec<T>`，T 需 `#[derive(FieldAccessor)]`） | — | — | — |
| item-count / count | 静态条目数量 | number | — | — |
| item-height | 单条目的固定高度 | number (px) | — | — |
| background-color | 背景色 | string | 颜色值 | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| :hover 块 | 条目悬停背景（background-color） | — | 颜色值 | 主题色 |
| :clicked 块 | 条目选中（锁定）背景（background-color） | — | 颜色值 | — |

## ListItemLayout（子节点）

| 说明 |
|------|
| 列表条目模板容器。其第一个子节点作为条目布局模板，按 `data` 逐条实例化；模板内用 `$字段名` 取当前项字段、`$index` 取序号。 |

## List Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击某个条目时（条目级） | `event.item_index` = 条目序号；`event.item_data` = 该条 display_value；`event.item_data_any` 可 downcast 为绑定数据结构体 |
| 模板内组件的 @click | 条目内带 handler 的交互组件被点击时 | 额外派发一个 @click，`event.value` = 子组件 handler 名，并携带同样的 `item_index` / `item_data` |

::: tip
回调中通过 `event.item_index` 取序号、`event.item_data_any` downcast 拿到被点击项的完整数据；若点击落在条目模板内某个带 handler 的子组件上，会再多派发一个 `event.value` 为 handler 名的 @click。
:::

## 相关组件

- [Table 表格](table.md)
- [Tree 树形控件](tree.md)
- [ScrollView 滚动容器](scrollview.md)
