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

### 可关闭 / 可添加（卡片式）

标签栏默认为**浏览器标签风格**：未选中标签是一枚四周闭合的圆角药丸卡片（与标签栏同底、仅描边）；**选中标签顶部圆角、底部开口**，以内容区同底色实心向下接入下方内容面板（`primary` 描边/文字），视觉上与内容连成一片。配色随主题自适应。
`closable` 让每个标签右侧显示 **×** 删除按钮，`addable` 在末尾显示 **+** 追加按钮——二者均为**可选开关，默认关闭**。

```qml
Tab {
    width: 460px
    height: 300px
    closable: true      // 每个标签显示 × 关闭按钮
    addable: true       // 末尾显示 + 追加按钮
    @close: "on_tab_close"   // 点击 ×：内置删除该页并回调（item_index=被删索引, item_data=原标题）
    @add: "on_tab_add"       // 点击 +：内置追加“标签 N”并选中后回调（item_index=新索引, item_data=新标题）
    @change: "on_tab_change" // 切换标签（item_index=新选中索引, item_data=标题）
    TabPage { title: "Tab 1" Label { text: "页 1" } }
    TabPage { title: "Tab 2" Label { text: "页 2" } }
    TabPage { title: "Tab 3" Label { text: "页 3" } }
}
```

> 点击 × 会**直接移除**对应标签页（选中索引自动收缩），点击 + 会**直接追加**一个默认标题页；两者随后分别派发 `@close` / `@add` 供应用侧同步数据。

### 无边框下划线风格（tab-style: "line"）

将 `tab-style` 设为 `"line"`（别名 `"underline"`）即切换为**无边框下划线风格**：标签为纯文字、**无卡片边框与外框**；选中项文字为主色并在底部绘制一条主色**下划线条**，标签条底部有一条分隔线。适用于截图那种简洁的行内标签。

```qml
Tab {
    width: 460px
    height: 260px
    tab-height: 40
    tab-style: "line"   // 无边框下划线风格（默认 "card" 为圆角卡片式）
    TabPage { title: "Tab-0" Label { text: "页 0" } }
    TabPage { title: "Tab-1" Label { text: "页 1" } }
    TabPage { title: "Tab-2" Label { text: "页 2" } }
}
```

> 字符串属性值需加引号（`tab-style: "line"`）。下划线风格同样支持 `closable` / `addable`（以纯文字 × / + 呈现）；因无外框，`border-*` 属性在该风格下不作用于标签条。

## 标签条溢出横向滚动

标签卡片总宽（按标题字符数估算，`closable` 时每枚再预留 × 区）超出 `Tab` 宽度时，标签条自动进入溢出态，无需任何开关：

- **叠加式横向滚动条**：在条带底缘叠画一条 4px 细滚动条（不占用布局高度），轨道底为 `theme.on_surface_color` 半透明、滑块取 `theme.list_scrollbar_color`；滑块可拖拽，点击轨道可直接跳到该位置。
- **`+` 按钮钉在右缘**：`addable` 时，溢出后的 `+` 不再排在内容末尾（会被滚出视口），而是固定在条带右缘，不随标签滚动——与 Table 锁定列同一语义；标签可视区相应让出按钮宽度，滚出的卡片不会滑到按钮下方。未溢出时 `+` 仍紧跟最后一张标签。
- **滚轮归属**：光标落在标签条带内（高度 `tab-height`）且已溢出时，滚轮**独占给标签条**做横向推动（下滚=右移，触控板横向增量优先），即使已到左右边界也不穿透；光标在内容区时滚轮仍交回外层 `ScrollView`。
- **自动滚入视口**：点选标签、`add_page` / 点击 `+` 新增标签时，若目标卡片在视口外则以最小滚动量对齐左/右缘；删除标签后滚动偏移会回收至新的可滚范围，避免尾部空白。

## Tab Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| tab-height | 标签栏高度（px） | number | — | 36 |
| tab-style | 标签栏风格（值需加引号） | string | `"card"`（圆角卡片）/ `"line"`（无边框下划线，别名 `"underline"`） | `"card"` |
| closable | 每个标签显示 × 删除按钮 | bool | true / false | false |
| addable | 末尾显示 + 追加按钮 | bool | true / false | false |
| background-color | 内容区背景色（可渐变，值需加引号） | string | 颜色值 | 无 |
| border-width | 边框宽度（px） | number | — | 无 |
| border-color | 边框颜色（可渐变，值需加引号） | string | 颜色值 | 无 |
| border-radius | 内容区边框圆角（px） | number | — | 0 |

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
| `handle_mouse_pressed(mx, my)` | 点击标签条：命中主体选中 / × 删除 / + 追加 / 拖动溢出滚动条滑块 | `TabStripAction`（`Selected`/`Closed`/`Added`/`StripThumb`/`Ignored`） |
| `strip_scroll_by(delta)` | 按偏移推动标签条（正值=右移），钳制后返回是否变化 | `bool` |
| `strip_can_hscroll()` | 标签条是否已溢出可横向滚动 | `bool` |

## Tab Events

Tab 通过标签条交互派发以下 DSL 事件（`@change` / `@close` / `@add` 回调名注册在 `Tab` 节点上）：

| 事件 | 触发时机 | 携带数据 |
|------|----------|----------|
| `@change` | 点击标签主体切换选中页 | `item_index`=新选中索引，`item_data`=标题 |
| `@close` | `closable` 下点击某标签的 × | `item_index`=被删索引，`item_data`=原标题 |
| `@add` | `addable` 下点击 + （未溢出时末尾、溢出时钉在条带右缘） | `item_index`=新页索引，`item_data`=新标题 |

::: warning 注意
- 标签宽度按标题字符数估算（`20 + 标题字节长度 × 9`），`closable` 时每枚再右侧预留 × 区宽度；从左到右依次排布。
- 仅标签条区域（高度 `tab-height`）响应切页 / 关闭 / 添加点击；页内组件的交互由 Tab 转发。条带底部 4px 为溢出滚动条命中带（含 1px 上容差），其优先级高于标签卡片。
- 点击 × 会真实删除该页、点击 + 会真实追加页（默认标题「标签 N」）；应用可据 `@close`/`@add` 回调同步自身数据模型。
- 内容页组件被缓存复用，切换页不会重建，避免输入焦点/状态丢失。
:::

## 相关组件

- [Container 容器](container.md)
- [ScrollView 滚动容器](scrollview.md)
- [Input 输入框](input.md)
