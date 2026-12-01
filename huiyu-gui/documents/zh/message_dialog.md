# MessageBox 消息框

## 概述

消息框（MessageBox，位于 `message_dialog` 模块）是一个模态对话框，用于向用户展示**信息 / 警告 / 错误 / 成功**四类消息，并根据消息类型显示对应图标与颜色。用户操作结果通过 `MessageBoxResult` 返回。

::: tip DSL 支持
MessageBox **是 DSL 组件**，可在 `.ui` 中以 `MessageBox` 标签声明（缺省尺寸宽 400、高 200）。声明后默认隐藏，由命令式 `global_api::show_message_box_by_ui_name` 触发显示（注册 Overlay 模态浮层）；也可在 Rust 侧构造、`show()` 后调用 `render` 绘制，并按需 `set_result`。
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
    huiyu_gui_core::common::global_api::show_message_box_by_ui_name(&self.ui_name);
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
