# Notification 通知

## 概述

通知（Notification）悬浮在窗口角落，在自动关闭前常驻，常用于系统级的消息提示。通知属于 Overlay 浮层，不随 ScrollView 滚动。推荐使用 Rust API 弹出。

## 代码演示

### 基础用法

```rust
#[callback]
async fn notify_info(&mut self) {
    huiyu_gui_core::app::app::Application::notification(
        "Info",                                   // 标题
        "This is an info notification",           // 内容
        huiyu_gui_core::component::widget::common::MessageType::Info, // 类型
        3000,                                     // 显示时长（毫秒）
    );
}
```

### 四种类型

```rust
Application::notification("Success", "操作成功", MessageType::Success, 3000);
Application::notification("Warning", "请注意",   MessageType::Warning, 3000);
Application::notification("Error",   "操作失败", MessageType::Error,   3000);
Application::notification("Info",    "提示信息", MessageType::Info,    3000);
```

| MessageType | 语义     |
|-------------|----------|
| `Info`      | 一般信息 |
| `Success`   | 成功反馈 |
| `Warning`   | 警告提示 |
| `Error`     | 错误反馈 |

### .ui 静态声明

也可在 `.ui` 文件中声明 Notification 组件（一般用于调试固定提示）。

```qml
Notification {
    x: 620
    y: 60
    width: 320
    height: 120
    title: "Notice"
    message: "This is a static notification."
    type: warning            # info / success / warning / error
    duration: 5000
    position: top-right      # top-right / bottom-right / top-left / bottom-left / top-center / bottom-center
    show-close: true
    visible: true
}
```

## Notification Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| title | 通知标题 | string | — | — |
| message | 通知内容 | string | — | — |
| type | 通知类型 | string | info / success / warning / error | info |
| duration | 显示时长（毫秒） | number | — | — |
| position | 弹出位置 | string | top-right / bottom-right / top-left / bottom-left / top-center / bottom-center | top-right |
| show-close | 是否显示关闭按钮 | boolean | true / false | true |
| visible | 是否可见 | boolean | true / false | — |

## 相关组件

- [Dialog 对话框](dialog.md)
- [Popover 弹出面板](popover.md)
- [Loading 加载中](loading.md)
