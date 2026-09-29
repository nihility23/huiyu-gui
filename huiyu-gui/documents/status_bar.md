# StatusBar 状态栏

## 概述

状态栏（StatusBar）位于窗口底部，可容纳多个**信息面板**（`StatusPanel`），每个面板有独立宽度与对齐方式（左/中/右/拉伸）。它还支持显示**临时消息**——在指定时长内覆盖所有面板，超时后自动清除。

::: warning 注意
StatusBar **不是 DSL 组件**，需在 Rust 侧构造面板并在渲染循环中调用 `update` / `render`。
:::

## 代码演示

### 构造多面板状态栏

```rust
use huiyu_gui_core::component::widget::common::Alignment;

let mut bar = StatusBar::new(0.0, 575.0, 800.0);
bar.add_panel("就绪", 200.0);
bar.add_panel_with_align("已连接", 150.0, Alignment::Center);
bar.add_panel_with_align("CPU: 12%", 150.0, Alignment::End);
```

### 更新面板文本

```rust
bar.set_panel_text(0, "正在处理…");
```

### 显示临时消息（3 秒）

```rust
bar.show_message("保存成功", 3000);

// 每帧调用以处理超时
bar.update();
```

## StatusBar API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width)` | 创建状态栏，高度固定 25，默认可见 | `StatusBar` |
| `add_panel(content, width)` | 追加一个面板（默认左对齐） | — |
| `add_panel_with_align(content, width, align)` | 追加带对齐方式的面板 | — |
| `set_panel_text(index, text)` | 更新指定面板文本（越界忽略） | — |
| `show_message(message, duration_ms)` | 显示临时消息并在指定毫秒后自动清除 | — |
| `clear_message()` | 立即清除临时消息 | — |
| `update()` | 检查并清除超时的临时消息（每帧调用） | — |
| `get_temporary_message()` | 获取当前临时消息 | `Option<&String>` |
| `render(render)` | 绘制状态栏 | — |

## StatusPanel API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(content, width)` | 创建面板（默认 `Alignment::Start`） | `StatusPanel` |
| `with_alignment(align)` | 设置对齐方式（链式） | `Self` |

::: warning 注意
- 存在临时消息时，其以黄色文本优先显示，**覆盖**所有面板；清除或超时后恢复面板。
- `update()` 需被周期调用才能按时清除临时消息。
- 面板之间以 1px 分割线区隔。
:::

## 相关组件

- [Menu 菜单栏](menu_bar.md)
- [ToolBar 工具栏](tool_bar.md)
