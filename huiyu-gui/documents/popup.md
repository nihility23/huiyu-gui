# Popup 弹出面板（Popover）

## 概述

弹出面板（Popup）是一个轻量级的浮动内容面板，通过 **Overlay 层**渲染，因此可以覆盖在其兄弟组件之上。它带阴影、边框与内边距，支持"点击外部自动关闭"。可在 `.ui` 文件中通过 `Popup` 标签声明。

::: tip 命名说明
`Popover` 只是 Element UI 的叫法；本框架中它**不是独立的 DSL 标签**——对应的组件与标签统一为 `Popup`（同一实现）。本文即 Popup / Popover 的合并说明。
:::

## 代码演示

### 基础用法

```qml
Popup {
    x: 120px
    y: 80px
    width: 220px
    height: 100px
    content: "这是一段弹出内容"
    visible: true
    shadow: true
    padding: 12
    close-on-click-outside: true
}
```

## Popup Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| x / y | 弹出位置（相对窗口） | number (px) | — | 布局定位 |
| width / height | 面板尺寸 | number (px) | — | 布局定位 |
| content | 面板内容文本 | string | — | `""` |
| visible | 是否可见 | boolean | true / false | `false` |
| close-on-click-outside | 点击面板外部是否自动关闭 | boolean | true / false | `true` |
| shadow | 是否显示阴影 | boolean | true / false | `true` |
| padding | 内容内边距 | number (px) | — | `12` |

## Popup API

| 方法 | 说明 | 返回 |
|------|------|------|
| `set_content(content)` | 设置面板文本 | — |
| `show()` | 显示面板 | — |
| `show_at(x, y)` | 在指定位置显示 | — |
| `hide()` | 隐藏面板 | — |
| `handle_mouse_click(mx, my)` | 处理点击：命中内部返回 `true`；点击外部且开启关闭开关时自动 `hide()` | `bool` |
| `handle_mouse_move(mx, my)` | 更新悬停状态 | — |
| `create_overlay_entry(source_id)` | 生成 Overlay 渲染/点击条目（由框架收集） | `OverlayEntry` |

## Popup Events

::: warning 当前无事件
`Popup` 目前**不派发任何可绑定事件**：点击外部关闭、显示 / 隐藏均只改变内部 `is_visible` 状态，不产生 `@change` / `@close`。显隐请通过 `visible` 字段双向绑定控制；需要"点击外部关闭后做某事"时，可在触发按钮的 `@click` 里自行切换 `visible`。
:::

::: warning 注意
- Popup 主体 `render` 为空，全部内容经 Overlay 层绘制，可盖在兄弟组件之上。
- 属 Overlay 浮层，应放在 `Window` 下而非 ScrollView 内，以免随滚动偏移。
- 背景/边框颜色取自主题（`surface_color` / `border_color`），当前 DSL 不解析自定义颜色属性。
- 内容仅支持纯文本，字号固定 14，靠 `padding` 定位在左上内边距处。
:::

## 触发显示（命令式）

除 `visible` 绑定外，可由 View 主动弹出：

| 方法 | 说明 |
|------|------|
| `global_api::show_popup_by_ui_name(ui_name)` | 按视图名找到其 Popup 并显示 |
| `registry.show_popup(widget_id)` | 按组件 ID 显示（回调中常用） |

## 键盘 / 无障碍（M33）

- **无障碍**：`accessible-name`/`accessible-role`/`accessible-hidden` 三属性对 Popup 及其子件生效
  （`accessible-hidden: true` 的装饰子件整节点退出无障碍树）。见 [无障碍 accessibility](accessibility.md)。
- **模态焦点域**：M33·K2 的封闭/归还只面向 `Dialog`/`Drawer`/`FloatLayout` 三类宿主；`Popup` 当前**不是**
  模态焦点域宿主（其 `focusable_inner_ids` 默认空），Tab 行为不变（诚实边界）。

## 相关组件

- [Tooltip 文字提示](tooltip.md)
- [Dialog 对话框](dialog.md)
