# Dialog 对话框

## 概述

对话框（Dialog）是在保留当前视图的情况下打开一个模态窗口，常用于确认、提示或表单录入。Dialog 属于 Overlay 浮层，放在 `Window` 下（而非 ScrollView 内），不随滚动偏移。

## 代码演示

### 基础用法

声明时默认隐藏（`visible: false`），由按钮回调触发显示。

```qml
Window {
    # ... 页面内容
    Dialog {
        x: 300
        y: 200
        width: 360
        height: 240
        title: "Dialog Title"
        content: "This is a modal dialog with all components demo."
        modal: true
        visible: false
    }
}
```

```rust
#[callback]
async fn show_dialog(&mut self) {
    huiyu_gui_core::ui::widget_factory::WidgetFactory::show_dialog_by_ui_name(&self.ui_name);
}
```

::: tip 提示
上述 `show_dialog_by_ui_name` 按当前视图的 `.ui` 文件定位其中声明的 Dialog。若视图中声明了多个 Dialog，配合 `visible` 属性的运行期更新（`set_widget_attr(widget_id, "visible", "true")`）控制具体弹窗。
:::

## Dialog Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| x / y | 弹窗位置（相对窗口） | number (px) | — | — |
| width / height | 弹窗尺寸 | number (px) | — | — |
| title | 标题栏文字 | string | — | — |
| content | 内容文本 | string | — | — |
| modal | 是否模态（阻塞底层交互） | boolean | true / false | true |
| visible | 是否可见 | boolean | true / false | false |

## Dialog Events

`Dialog` 在关闭时**同时**派发一个通用 `@click`（携带结果字符串）和一个语义化事件 `@confirm` / `@cancel` / `@close`（对照源码 `WidgetRegistry`）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @confirm | 点击**确认**按钮关闭时 | 无 value |
| @cancel | 点击**取消**按钮关闭时 | 无 value |
| @close | 点击**关闭(X)按钮**或点击模态蒙版关闭时 | 无 value |
| @click | 上述任一关闭动作都会**额外**派发 | `event.value` = `"confirm"` / `"cancel"` / `"close"` |

```qml
Dialog {
    title: "提示"
    content: "确认删除？"
    visible: {{show}}
    @confirm: "on_dialog_confirm"
    @cancel:  "on_dialog_cancel"
    @close:   "on_dialog_close"
}
```

```rust
// 语义化事件：分别在确认 / 取消 / 关闭时触发，无需判断 value
#[callback]
async fn on_dialog_confirm(&mut self) {
    info!("用户点击确认");
    // ... 执行确认逻辑，并关闭弹窗
}

#[callback]
async fn on_dialog_cancel(&mut self) {
    info!("用户点击取消");
}

#[callback]
async fn on_dialog_close(&mut self) {
    info!("用户关闭弹窗");
}
```

::: tip
- `@confirm` / `@cancel` / `@close` 三者互斥，一次关闭只会触发其中之一；它们与 `@click` **同时**派发，可按需选用（用 `@click` + `value` 一个回调处理，或用三个语义化回调分别处理）。
- 关闭后如使用 `visible` 双向绑定，需在回调里把绑定的 `show` 字段置为 `false` 以同步模型状态。
:::

## 相关组件

- [Popover 弹出面板](popover.md)
- [Notification 通知](notification.md)
- [Button 按钮](button.md)
