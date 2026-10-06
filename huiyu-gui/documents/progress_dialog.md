# ProgressDialog 进度对话框

## 概述

进度对话框（ProgressDialog）是一个模态对话框，用于展示长时间操作的进度：包含标题栏、状态消息、进度条与百分比文本，并支持取消。进度以 `min_value ~ max_value` 区间衡量，实际显示为百分比。

::: tip DSL 支持
ProgressDialog **是 DSL 组件**，可在 `.ui` 中以 `ProgressDialog` 标签声明（缺省尺寸宽 420、高 180）。声明后默认隐藏，由命令式 `WidgetFactory::show_progress_dialog_by_ui_name` 触发显示；运行中可经 `set_widget_attr` 推送 `progress` / `message` 更新进度，也可在 Rust 侧构造并在循环中 `set_progress`、调用 `render`。
:::

### DSL 用法

```qml
Window {
    # ... 页面内容
    ProgressDialog {
        title: "正在处理"
        message: "导出中…"
        min: 0
        max: 100
        progress: 45
    }
}
```

```rust
#[callback]
async fn start_task(&mut self) {
    huiyu_gui_core::ui::widget_factory::WidgetFactory::show_progress_dialog_by_ui_name(&self.ui_name);
}
```

## ProgressDialog DSL Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| x / y | 弹窗位置（相对窗口） | number (px) | — | — |
| width / height | 弹窗尺寸（≤1 时回退默认） | number (px) | — | 420 × 180 |
| title | 标题栏文字 | string | — | `"Progress"` |
| message | 状态消息 | string | — | `"Working..."` |
| min / max | 进度区间 | number | — | 0 / 100 |
| progress | 初始进度值（自动 clamp 到区间） | number | — | 0 |

## 代码演示

### 基本用法

```rust
let mut pd = ProgressDialog::new(200.0, 160.0, 360.0, 160.0)
    .with_title("正在处理")
    .with_message("导出中…");
pd.set_range(0.0, 100.0);
pd.show();
```

### 推进进度

```rust
pd.set_progress(45.0);
pd.set_message("已处理 45%");

if pd.get_percentage() >= 100.0 {
    pd.hide();
}
```

### 取消操作

```rust
if user_clicked_cancel {
    pd.cancel();
}
if pd.is_canceled {
    // 中止后台任务
}
```

## ProgressDialog API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建对话框，标题 `"Progress"`、消息 `"Working..."`、区间 0~100、模态 | `ProgressDialog` |
| `with_title(title)` | 设置标题（链式） | `Self` |
| `with_message(message)` | 设置状态消息（链式） | `Self` |
| `set_range(min, max)` | 设置进度区间 | — |
| `set_progress(value)` | 设置当前进度（自动 clamp 到区间） | — |
| `set_message(message)` | 更新状态消息 | — |
| `show()` | 显示并重置取消标志 | — |
| `hide()` | 隐藏 | — |
| `cancel()` | 标记为已取消（置 `is_canceled`） | — |
| `get_percentage()` | 计算当前百分比 | `f32`（0~100） |
| `render(render)` | 绘制对话框 | — |

## 字段

| 字段 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| progress | 当前进度值 | `f32` | 0 |
| min_value / max_value | 进度区间 | `f32` | 0 / 100 |
| show_percentage | 是否显示百分比文本 | `bool` | `true` |
| cancel_button | 是否显示取消按钮 | `bool` | `true` |
| is_canceled | 用户是否已取消 | `bool` | `false` |
| is_modal | 是否模态 | `bool` | `true` |

::: warning 注意
- `set_progress` 会自动限制在 `[min, max]` 内；区间为 0 时百分比返回 0。
- 模态时绘制半透明黑色遮罩。
- 进度条填充色为蓝色 (100,150,250)，随百分比按比例绘制宽度。
:::

## 相关组件

- [Progress 进度条](progress.md)
- [MessageBox 消息框](message_dialog.md)
- [Loading 加载](loading.md)
