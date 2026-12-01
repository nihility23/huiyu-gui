# ProgressDialog 进度对话框

## 概述

进度对话框（ProgressDialog）是一个模态对话框，用于展示长时间操作的进度：包含标题栏、状态消息、进度条与百分比文本，并支持取消。进度以 `min_value ~ max_value` 区间衡量，实际显示为百分比。

::: tip DSL 支持
ProgressDialog **是 DSL 组件**，可在 `.ui` 中以 `ProgressDialog` 标签声明（缺省尺寸宽 420、高 180）。声明后默认隐藏，由命令式 `global_api::show_progress_dialog_by_ui_name` 触发显示；运行中可经 `set_widget_attr` 推送 `progress` / `message` 更新进度，也可在 Rust 侧构造并在循环中 `set_progress`、调用 `render`。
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
    huiyu_gui_core::common::global_api::show_progress_dialog_by_ui_name(&self.ui_name);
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

<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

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
