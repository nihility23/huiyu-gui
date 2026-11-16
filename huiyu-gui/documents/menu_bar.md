# MenuBar 菜单栏

## 概述

菜单栏（MenuBar）是位于界面顶部的水平菜单条，由若干**顶级菜单**组成，每个顶级菜单可携带一个**下拉子菜单**。子菜单项支持普通项、复选框项、单选框项和分隔线，并可显示快捷键。点击顶级菜单展开对应子菜单，点击子项返回其索引。

::: tip 用法
MenuBar 同时支持 **DSL 声明**（`.ui` 中 `MenuBar` + `Menu`/`MenuItem` 子节点）与 **Rust API** 手动构造两种方式。
:::

### DSL 声明（.ui）

```qml
MenuBar {
    width: 800px
    theme: light               # light → 融入浅色顶部；默认深色
    Menu {
        label: "文件"
        MenuItem { label: "新建" shortcut: "Ctrl+N" @click: "on_new" }
        MenuItem { label: "打开" shortcut: "Ctrl+O" @click: "on_open" }
    }
}
```

> 子菜单项的 `@click` 作为 handler 名随 `MenuItem` 一起注册，点击时派发。分隔线/复选/单选等高级型态仍需 Rust API 构造。

## 代码演示

### 构造菜单栏

```rust
let mut bar = MenuBar::new(0.0, 0.0, 800.0);

let file_menu = MenuItem::new("文件").with_submenu(vec![
    MenuItem::new("新建").with_shortcut("Ctrl+N"),
    MenuItem::set_separator(),
    MenuItem::new("打开").with_shortcut("Ctrl+O"),
    MenuItem::new("退出"),
]);
let view_menu = MenuItem::new("视图").with_submenu(vec![
    MenuItem::new("工具栏").set_checkbox(),
    MenuItem::new("状态栏").set_checkbox(),
]);

bar.add_menu(file_menu);
bar.add_menu(view_menu);
```

### 处理点击

```rust
if let Some((menu_index, item_index)) = bar.handle_click(mx, my) {
    match item_index {
        Some(i) => { /* 选中了 menus[menu_index] 的第 i 个子项 */ }
        None => { /* 展开/切换了顶级菜单 menu_index */ }
    }
}
```

## MenuBar Attributes（DSL）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| theme | 主题（`light` 融入浅底） | string | 深色 |
| width | 菜单栏宽度（未给时回退 200） | number (px) | — |

### Menu / MenuItem（子节点）

| 参数 | 说明 | 适用 |
|------|------|------|
| label | 菜单/子项文本 | Menu / MenuItem |
| shortcut | 快捷键文本 | Menu / MenuItem |
| @click | 子项点击回调 handler 名 | MenuItem |

## MenuBar API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width)` | 创建菜单栏，高度固定 30 | `MenuBar` |
| `add_menu(menu)` | 追加一个顶级菜单 | — |
| `open_menu_at_index(index)` | 展开指定顶级菜单 | — |
| `close_menu()` | 关闭当前展开的子菜单 | — |
| `handle_click(mx, my)` | 处理点击，返回 `(顶级菜单索引, 可选子项索引)` | `Option<(usize, Option<usize>)>` |
| `get_menus()` / `get_menu_count()` | 获取菜单项 / 数量 | `&[MenuItem]` / `usize` |
| `render(render)` | 绘制菜单栏及展开的子菜单 | — |

## MenuItem API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(label)` | 创建普通菜单项（`enabled` 默认 `true`） | `MenuItem` |
| `with_shortcut(shortcut)` | 设置快捷键文本（链式） | `Self` |
| `with_submenu(items)` | 设置子菜单项列表（链式） | `Self` |
| `set_checkbox()` | 标记为复选框项（链式） | `Self` |
| `set_radio()` | 标记为单选框项（链式） | `Self` |
| `set_separator()` | 创建一个分隔线项（静态方法） | `MenuItem` |

### MenuItem 字段

| 字段 | 说明 | 类型 |
|------|------|------|
| label | 显示文本 | `String` |
| item_type | 项类型 | `MenuItemType` |
| enabled | 是否可用（禁用呈灰色） | `bool` |
| checked | 是否勾选（复选/单选） | `bool` |
| shortcut | 快捷键文本 | `Option<String>` |
| submenu | 子菜单项 | `Option<Vec<MenuItem>>` |

**MenuItemType**：`Normal` / `Checkbox` / `Radio` / `Separator`。

::: warning 注意
- 顶级菜单宽度按 `label 字符数 × 10 + 20` 估算，子菜单面板宽度固定 150、项高 25。
- 分隔线项不可点击、无文本。
- 复选/单选的 `checked` 状态需在业务侧自行翻转后重绘。
:::

## 相关组件

- [Tree 树形控件](tree.md)
- [ToolBar 工具栏](tool_bar.md)
- [Dropdown 下拉菜单](dropdown.md)
- [ContextMenu 右键菜单](context_menu.md)
