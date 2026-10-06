# Steps 步骤条

## 概述

步骤条（Steps）以横向节点展示多步骤流程的进度，每个步骤是一个带序号的圆点和下方标签。步骤状态随当前步自动推导：**已完成**（绿色）、**当前**（蓝色）、**未开始**（灰色），亦可单独标记为**错误**（红色）。已完成步骤之间的连接线呈绿色。

::: tip 用法
Steps 同时支持 **DSL 声明**（`.ui` 中以 `Steps` 标签 + `Step` 子节点）与 **Rust API** 手动构造两种方式。
:::

### DSL 声明（.ui）

```qml
Steps {
    width: 600px
    height: 80px
    current: 1                 # 当前步索引（从 0）
    Step { label: "填写信息" }
    Step { label: "确认订单" }
    Step { label: "支付" }
    Step { label: "完成" }
}
```

## 代码演示

### 构造步骤条

```rust
let mut steps = Steps::new(40.0, 30.0, 600.0, 90.0);
steps.add_step("填写信息");
steps.add_step("确认订单");
steps.add_step("支付");
steps.add_step("完成");
```

### 带图标 / 导航

```rust
steps.add_step_with_icon("上传", '📤');
steps.next_step();      // 前进一步
steps.prev_step();      // 后退一步
steps.go_to_step(2);    // 跳到第 3 步
```

### 标记某步出错

```rust
steps.set_step_error(1);
```

## Steps Attributes（DSL）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| current | 当前步骤索引（从 0） | number | 0 |
| width / height | 尺寸 | — | 宽至少 200 / 高 80 |

### Step（子节点）

| 参数 | 说明 | 类型 |
|------|------|------|
| label | 步骤标签文本 | string |

## Steps API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建步骤条，当前步为 0 | `Steps` |
| `add_step(label)` | 追加一个步骤 | — |
| `add_step_with_icon(label, icon)` | 追加带图标的步骤 | — |
| `go_to_step(index)` | 跳转到指定步（更新各步状态） | — |
| `next_step()` / `prev_step()` | 前进 / 后退一步 | — |
| `set_step_error(index)` | 将指定步标记为错误 | — |
| `get_current_step()` | 获取当前步骤 | `Option<&Step>` |
| `render(render)` | 绘制步骤条 | — |

## Step API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(label)` | 创建步骤（默认 `Inactive`） | `Step` |
| `with_icon(icon)` | 设置图标字符（链式） | `Self` |
| `set_status(status)` | 手动设置状态 | — |

## StepStatus

`Inactive`（灰）/ `Active`（蓝，当前）/ `Completed`（绿，已完成）/ `Error`（红，错误）。

::: warning 注意
- 调用 `go_to_step / next_step / prev_step` 会按位置自动重算各步状态：`< current` 为已完成、`= current` 为当前、`> current` 为未开始。
- `set_step_error` 单独覆盖某步为错误态，直到下次状态重算被覆盖。
- 渲染时圆点始终显示步骤序号 `1..n`（图标字段目前不参与绘制，仅记录）。
:::

## 相关组件

- [Progress 进度条](progress.md)
- [Badge 徽标](badge.md)
