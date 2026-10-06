# ToolBar 工具栏

## 概述

工具栏（ToolBar）是一排等宽图标/文本按钮的横向集合，常用于承载快捷操作。每个按钮带唯一 `id`，支持图标或文本显示、悬停高亮和禁用置灰。点击命中时返回按钮 `id`。

::: tip 用法
ToolBar 同时支持 **DSL 声明**（`.ui` 中 `ToolBar` + `ToolButton` 子节点）与 **Rust API** 手动构造两种方式。
:::

### DSL 声明（.ui）

```qml
ToolBar {
    width: 400px
    height: 36px
    ToolButton { label: "新建" @click: "on_new" }
    ToolButton { label: "保存" icon: "\u{1F4BE}" @click: "on_save" }
}
```

> `icon` 取首个字符作为图标字形；按钮的 `id` 由 DSL 按出现顺序自动从 0 递增，`@click` 为对应 handler。

## 代码演示

### 构造工具栏

```rust
let mut bar = ToolBar::new(0.0, 40.0, 400.0, 36.0);
bar.add_button("新建", 1);
bar.add_button_with_icon("保存", '💾', 2);
bar.add_button_with_icon("打印", '🖨', 3);
```

### 处理点击与悬停

```rust
if let Some(id) = bar.handle_click(mx, my) {
    match id {
        1 => { /* 新建 */ }
        2 => { /* 保存 */ }
        _ => {}
    }
}
bar.handle_hover(mx, my);   // 更新悬停状态
```

### 禁用按钮

```rust
if let Some(btn) = bar.buttons.iter_mut().find(|b| b.id == 3) {
    btn.set_enabled(false);
}
```

## ToolBar Attributes（DSL）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| width / height | 尺寸 | — | 宽至少 200 / 高 40 |

### ToolButton（子节点）

| 参数 | 说明 | 类型 |
|------|------|------|
| label | 文本标签 | string |
| icon | 图标（取首字符） | string |
| @click | 点击回调 handler 名 | string |

## ToolBar API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建工具栏（按钮宽 40、间距 5） | `ToolBar` |
| `add_button(label, id)` | 追加文本按钮 | — |
| `add_button_with_icon(label, icon, id)` | 追加带图标按钮 | — |
| `handle_click(mx, my)` | 命中按钮返回其 `id`，否则 `None` | `Option<usize>` |
| `handle_hover(mx, my)` | 更新各按钮悬停状态 | — |
| `render(render)` | 绘制工具栏 | — |

## ToolBarButton API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(label, id)` | 创建按钮（默认可用） | `ToolBarButton` |
| `with_icon(icon)` | 设置图标字符（链式） | `Self` |
| `set_enabled(enabled)` | 启用 / 禁用 | — |

### ToolBarButton 字段

| 字段 | 说明 | 类型 |
|------|------|------|
| label | 文本标签 | `String` |
| icon | 图标字符（有则优先显示图标） | `Option<char>` |
| id | 按钮唯一标识（点击返回值） | `usize` |
| is_enabled | 是否可用（禁用置灰） | `bool` |
| is_hovered / is_pressed | 悬停 / 按下状态 | `bool` |

::: warning 注意
- 有 `icon` 时显示图标字符，否则显示 `label` 文本。
- 悬停且可用时按钮背景高亮并带蓝色边框；禁用时文字呈灰色、不响应高亮。
:::

## 相关组件

- [Button 按钮](button.md)
- [Menu 菜单栏](menu_bar.md)
