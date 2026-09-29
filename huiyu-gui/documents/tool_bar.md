# ToolBar 工具栏

## 概述

工具栏（ToolBar）是一排等宽图标/文本按钮的横向集合，常用于承载快捷操作。每个按钮带唯一 `id`，支持图标或文本显示、悬停高亮和禁用置灰。点击命中时返回按钮 `id`。

::: warning 注意
ToolBar **不是 DSL 组件**，需在 Rust 侧添加按钮并调用 `render` / `handle_click` / `handle_hover`。
:::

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
- [StatusBar 状态栏](status_bar.md)
