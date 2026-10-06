# MessageBox 消息框

## 概述

消息框（MessageBox，位于 `message_dialog` 模块）是一个模态对话框，用于向用户展示**信息 / 警告 / 错误 / 成功**四类消息，并根据消息类型显示对应图标与颜色。用户操作结果通过 `MessageBoxResult` 返回。

::: tip DSL 支持
MessageBox **是 DSL 组件**，可在 `.ui` 中以 `MessageBox` 标签声明（缺省尺寸宽 400、高 200）。声明后默认隐藏，由命令式 `WidgetFactory::show_message_box_by_ui_name` 触发显示（注册 Overlay 模态浮层）；也可在 Rust 侧构造、`show()` 后调用 `render` 绘制，并按需 `set_result`。
:::

### DSL 用法

```qml
Window {
    # ... 页面内容
    MessageBox {
        title: "提示"
        message: "操作已完成"
        type: "success"   # info / warning / error / success
    }
}
```

```rust
#[callback]
async fn show_msg(&mut self) {
    huiyu_gui_core::ui::widget_factory::WidgetFactory::show_message_box_by_ui_name(&self.ui_name);
}
```

## MessageBox DSL Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| x / y | 弹窗位置（相对窗口） | number (px) | — | — |
| width / height | 弹窗尺寸（≤1 时回退默认） | number (px) | — | 400 × 200 |
| title | 标题栏文字 | string | — | `"Message"` |
| message | 消息内容 | string | — | — |
| type | 消息类型（决定图标与颜色） | string | info / warning / error / success | info |

## 代码演示

### 显示一条信息消息

```rust
use huiyu_gui_core::component::widget::common::MessageType;

let mut box_ = MessageBox::new(200.0, 150.0, 360.0, 180.0)
    .with_title("提示")
    .with_message("操作已完成")
    .with_type(MessageType::Success);
box_.show();
```

### 读取用户结果

```rust
box_.set_result(MessageBoxResult::Ok);
match box_.result {
    Some(MessageBoxResult::Ok) => { /* 确认 */ }
    Some(MessageBoxResult::Cancel) => { /* 取消 */ }
    _ => {}
}
```

## MessageBox API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建消息框，标题默认 `"Message"`、类型 `Info`、模态 | `MessageBox` |
| `with_title(title)` | 设置标题（链式） | `Self` |
| `with_message(message)` | 设置消息内容（链式） | `Self` |
| `with_type(msg_type)` | 设置消息类型（链式） | `Self` |
| `show()` | 显示并清空上次结果 | — |
| `hide()` | 隐藏 | — |
| `set_result(result)` | 设置用户结果并隐藏 | — |
| `render(render)` | 绘制消息框 | — |

## 消息类型与图标

| MessageType | 图标 | 颜色 |
|-------------|------|------|
| Info | ℹ | 蓝 (100,150,250) |
| Warning | ⚠ | 黄 (250,200,100) |
| Error | ✖ | 红 (250,100,100) |
| Success | ✓ | 绿 (100,200,100) |

## MessageBoxResult

`Ok`（确定）/ `Cancel`（取消）/ `Yes`（是）/ `No`（否）/ `Abort`（中止）/ `Retry`（重试）/ `Ignore`（忽略）。

::: warning 注意
- 当前渲染仅提供单个 **OK** 按钮；`Yes/No/Abort/Retry/Ignore` 等结果需在业务侧根据交互自行 `set_result`。
- 模态时会绘制半透明黑色遮罩。
:::

## 相关组件

- [Dialog 对话框](dialog.md)
- [Notification 通知](notification.md)
- [ProgressDialog 进度对话框](progress_dialog.md)
