# Popover 弹出面板

## 概述

> **与 Popup 同源**：Popover 即 Element 的叫法，本框架中对应组件为 `Popup`（同一个 DSL 标签与实现）；完整属性与 API 另见 [Popup 弹出面板](popup.md)。

弹出面板（Popup，即 Element 中的 Popover）是在目标区域附近弹出一层浮层用来展示信息。与 [Dialog 对话框](dialog.md) 的区别是非模态、支持点击外部自动关闭。Popup 属于 Overlay 浮层，放在 `Window` 下，不随 ScrollView 滚动。

## 代码演示

### 基础用法

```qml
Window {
    # ... 页面内容
    Popup {
        x: 300
        y: 200
        width: 280
        height: 160
        content: "This is a popup panel. Click outside to close."
        shadow: true
        close-on-click-outside: true
        visible: false
    }
}
```

```rust
#[callback]
async fn show_popup(&mut self) {
    huiyu_gui_core::ui::widget_factory::WidgetFactory::show_popup_by_ui_name(&self.ui_name);
}
```

## Popup Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| x / y | 弹出位置（相对窗口） | number (px) | — | — |
| width / height | 面板尺寸 | number (px) | — | — |
| content | 内容文本 | string | — | — |
| shadow | 是否显示阴影 | boolean | true / false | true |
| close-on-click-outside | 点击外部是否关闭 | boolean | true / false | true |
| padding | 内容内边距 | number (px) | — | — |
| visible | 是否可见 | boolean | true / false | false |

## Popover Events

::: warning 当前无事件
`Popup` 目前**不派发任何可绑定事件**（对照源码 `WidgetRegistry`：点击外部关闭、显示/隐藏均只改变内部 `is_visible` 状态，不产生 `@change` / `@close` 等事件）。
显隐请通过 `visible` 字段双向绑定控制；需要"点击外部关闭后做某事"时，可在触发按钮的 `@click` 里自行切换 `visible`。
:::

## 相关组件

- [Dialog 对话框](dialog.md)
- [Notification 通知](notification.md)
