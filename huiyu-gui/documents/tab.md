# Tab 标签页

## 概述

选项卡（Tab）在顶部提供一排标签，点击标签切换下方内容页。每个标签页（TabPage）可携带一个**内容模板**（其子组件即该页内容）。Tab 会把鼠标、键盘、IME 等交互**转发**给当前页内的可交互组件（Input / TextArea / Slider / Splitter / Select / Button 等），并对内容做缓存以避免每帧重建。

## 命名关系：Tab / TabControl / TabPage / TabItem

`Tab` 与 `TabControl` **没有功能区别**——它们是同一个组件的两种标签写法：源码里走**同一个 match 分支**，都构造出同一个 Rust 结构体 `tab::TabControl`。`TabPage` 与 `TabItem` 同理，是“标签页”子节点的两种写法。

| 名称 | 角色 | 关系 |
|------|------|------|
| `Tab` | DSL 标签（**推荐主名**） | 与 `TabControl` 完全等价 |
| `TabControl` | DSL 标签（别名）/ Rust 结构体名 | 与 `Tab` 完全等价；也是内部实现类型的名字 |
| `TabPage` | 页子节点标签（**推荐主名**） | 与 `TabItem` 完全等价 |
| `TabItem` | 页子节点标签（别名） | 与 `TabPage` 完全等价 |

- 构造对照：`create_widget` 中 `"Tab" | "TabControl" => TabControl::new(...)`，`"TabPage" | "TabItem"` 解析为同一页。
- 属性、事件、渲染、交互转发**完全一致**，任选其一书写即可；本手册统一用 `Tab` / `TabPage`。
- 区别只在“为何两个名字”：`Tab` 是简写的主名，`TabControl` 沿用 Rust 结构体名（Qt `QTabWidget` 风格）作为兼容别名。

## 代码演示

### 基础用法

```qml
Tab {
    width: 400px
    height: 300px
    tab-height: 36

    TabPage {
        title: "基本"
        Label { text: "这是基本页" }
    }
    TabPage {
        title: "高级"
        Input { placeholder: "输入内容" }
    }
    TabPage {
        title: "关于"
        Label { text: "版本 1.0" }
    }
}
```

### 带样式的选项卡

```qml
Tab {
    width: 420px
    height: 320px
    background-color: #1e1e23
    border-color: #409EFF
    border-width: 1px
    border-radius: 6px
    TabPage { title: "A" }
    TabPage { title: "B" }
}
```

## Tab Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| tab-height | 标签栏高度（px） | number | — | 36 |
| background-color | 组件背景色 | string | 颜色值 | 无 |
| border-width | 边框宽度（px） | number | — | 无 |
| border-color | 边框颜色 | string | 颜色值 | 无 |
| border-radius | 边框圆角（px） | number | — | 0 |

### TabPage Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| title | 标签标题（`text` / `label` 为别名） | string | — | `""` |

标签页的**子组件**作为该页内容模板；无子组件时该页仅显示标题占位。

## Tab API

| 方法 | 说明 | 返回 |
|------|------|------|
| `add_page(title)` | 追加一个纯标题页 | `usize`（索引） |
| `add_page_with_template(title, template)` | 追加带内容模板的页 | `usize` |
| `select_page(index)` | 选中指定页 | — |
| `get_page_count()` | 页数量 | `usize` |
| `get_selected_title()` | 当前选中标题 | `Option<String>` |
| `handle_mouse_pressed(mx, my)` | 点击标签栏命中页并选中 | `Option<usize>` |

## Tab Events

Tab 不派发 DSL 事件；切页由点击标签栏内部处理，`selected_index` 反映当前页。

::: warning 注意
- 标签宽度按标题字符数估算（`20 + 标题长度 × 9`），从左到右依次排布。
- 仅标签栏区域（高度 `tab-height`）响应切页点击；页内组件的交互由 Tab 转发。
- 内容页组件被缓存复用，切换页不会重建，避免输入焦点/状态丢失。
:::

## 相关组件

- [Container 容器](container.md)
- [ScrollView 滚动容器](scrollview.md)
- [Input 输入框](input.md)
