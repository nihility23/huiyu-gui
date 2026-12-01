# Notification 通知

## 概述

通知（Notification）悬浮在窗口角落，在自动关闭前常驻，常用于系统级的消息提示。通知属于 Overlay 浮层，不随 ScrollView 滚动。推荐使用 Rust API 弹出。

## 代码演示

### 基础用法

```rust
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::component::widget::common::MessageType;

#[callback]
async fn notify_info(&mut self) {
    global_api::notification(
        "Info",                                   // 标题
        "This is an info notification",           // 内容
        MessageType::Info,                        // 类型
        3000,                                     // 显示时长（毫秒）
    );
}
```

### 四种类型

```rust
use huiyu_gui_core::component::widget::common::MessageType;

global_api::notification("Success", "操作成功", MessageType::Success, 3000);
global_api::notification("Warning", "请注意",   MessageType::Warning, 3000);
global_api::notification("Error",   "操作失败", MessageType::Error,   3000);
global_api::notification("Info",    "提示信息", MessageType::Info,    3000);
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

## Rust API

| 方法 | 说明 |
|------|------|
| `global_api::notification(title, message, message_type, duration_ms)` | 在当前窗口 overlay 层弹出通知，位置取默认（右上）。 |
| `global_api::notification_with_position(title, message, message_type, duration_ms, position)` | 同上并指定六向位置：`NotificationPosition::{TopRight, BottomRight, TopLeft, BottomLeft, TopCenter, BottomCenter}`（枚举位于 `component::widget::notification`）。 |

```rust
use huiyu_gui_core::component::widget::notification::NotificationPosition;

global_api::notification_with_position(
    "保存成功", "文件已写入磁盘", MessageType::Success, 2500, NotificationPosition::BottomRight,
);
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

## 相关组件

- [Dialog 对话框](dialog.md)
- [Popup 弹出面板](popup.md)
- [Loading 加载中](loading.md)
