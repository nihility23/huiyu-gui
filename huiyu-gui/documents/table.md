# Table 表格

## 概述

表格（Table）用于展示多条结构类似的数据，可对数据进行排序、对比等操作。列由 `Column` 子节点声明，行数据由 Rust 模型字段绑定。

## 代码演示

### 基础表格

```qml
Table {
    width: match_parent
    height: 240px
    data: {{table_data}}      # 绑定 Vec<ZooTableData>
    Column { field: "name"  title: "Name" width: 150 }
    Column { field: "age"   title: "Age"  width: 80 }
    Column { field: "city"  title: "City" width: 200 }
}
```

```rust
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTableData {
    pub name: String,
    pub age: u32,
    pub city: String,
}
```

### 可编辑单元格

`Column` 上设置 `editable: true` 后，双击该列单元格即可进入编辑模式。

```qml
Column { field: "city" title: "City" width: 200 editable: true }
```

若希望整个表格的所有列都可编辑，直接在 `Table` 上设置 `editable: true`（等价于给每一列都加上 `editable: true`）。

```qml
Table {
    data: {{table_data}}
    editable: true
    Column { field: "name" title: "Name" width: 150 }
    Column { field: "age" title: "Age" width: 90 }
}
```

### 自定义行模板

需要复杂行布局时，使用 `TableRowLayout` 子模板（内部组件通过 `$字段` 取当前行数据）。

```qml
Table {
    data: {{table_data}}
    Column { field: "name" title: "Name" width: 150 }
    TableRowLayout {
        HLayout {
            height: 40px
            Label { text: $name }
            Button { text: "Edit" @click: "on_row_edit" }
        }
    }
}
```

### 列合并与下拉编辑

`merge: true` 将相邻同值单元格纵向合并（如按部门/状态分组）；`editable: true` 配合 `options` 使该列编辑时以下拉枚举选择。

```qml
Table {
    data: {{staff_data}}
    :clicked { background-color: #ecf5ff; }
    Column { field: "dept"  title: "部门" width: 140 merge: true }
    Column { field: "name"  title: "姓名" width: 120 editable: true }
    Column { field: "state" title: "状态" width: 100 editable: true options: "在职,离职,休假" }
}
```

## Table Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| data | 行数据（绑定 `Vec<T>`，T 需 `#[derive(FieldAccessor)]`） | — | — | — |
| row-height | 数据行行高 | number (px) | — | — |
| header-height | 表头行高 | number (px) | — | — |
| background-color | 背景色 | string | 颜色值 | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| hover-bg-color | 行悬停背景色 | string | 颜色值 | 主题色 |
| :clicked 块 | 选中（锁定）行背景（`background-color`） | — | 颜色值 | 主题色 |
| editable | 是否让所有列变为可编辑 | boolean | true / false | false |

## Column Attributes（子节点）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| field | 对应数据字段名（缺失时回退 label） | string | — | — |
| title | 列标题（缺失时回退 header） | string | — | — |
| width | 列宽 | number (px) | — | 100 |
| editable | 单元格是否可编辑 | boolean | true / false | false |
| merge | 列级纵向合并：相邻同值单元格合并显示 | boolean | true / false | false |
| options | 列级下拉枚举选项（编辑时以下拉形式选择），逗号分隔字符串 | string | `"在职,离职,休假"` | — |

## Table Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击某一行时（行级） | `event.item_index` = 行号；`event.item_data` = 该行 `#[key]` 值；`event.item_data_any` 可 downcast 为行数据结构体 |
| 行模板内组件的 @click | 行内交互组件（带 handler）被点击时 | 额外派发一个 @click，`event.value` = 子组件 handler 名，并携带同样的 `item_index` / `item_data` |

::: tip
行级 @click 与行内组件 @click 复用同一事件类型，回调中通过 `event.value`（子组件 handler 名）与 `event.item_index` 区分处理。
:::

## 运行时方法（命令式）

经 `WidgetRegistry` 向下转型为 `Table` 后可调用：

| 方法 | 说明 |
|------|------|
| `set_data(Vec<T>)` / `set_data_any(..)` / `clear_data()` | 运行时替换 / 清空行数据 |
| `add_column(field, title, width)` / `add_column_full(..)` | 动态追加列（含 editable/merge/options） |
| `set_editable(bool)` | 运行期切换整表可编辑 |
| `set_row_height` / `set_header_height` | 调行高 / 表头高 |
| `get_row_count()` / `get_col_count()` / `get_columns()` | 读取行列信息 |
| `get_selected_key()` / `get_selected_display_value()` | 读取当前选中行 |

## 相关组件

- [List 列表](list.md)
- [Tree 树形控件](tree.md)
