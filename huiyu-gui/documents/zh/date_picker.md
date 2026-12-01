# DatePicker 日期选择器

## 概述

日期选择器（DatePicker）由一个输入框和一个弹出日历面板组成：点击输入框展开面板，面板内可切换月份并点选日期，选中后输入框以 `YYYY-MM-DD` 格式显示，面板自动收起。开启 `range: true` 后变为**开始/结束范围选择**：弹出的是**左右并排的两个月历**（形如 Element/Ant Design 的 `daterange`），在左侧日历选开始、右侧日历选结束（也可跨月、跨两侧任意点选），起止日期以主色实心高亮、区间内的日期以浅色带高亮；选定结束后面板收起，输入框显示 `YYYY-MM-DD ~ YYYY-MM-DD`。它实现了 `Widget` trait，可通过 `.ui` 文件的 `DatePicker` 标签声明。

## 代码演示

### 基础用法

```qml
DatePicker {
    width: 180px
    height: 32px
}
```

### 设置初始日期

同时给出 `year`、`month`、`day` 时，输入框初始即显示该日期。

```qml
DatePicker {
    width: 180px
    height: 32px
    year: 2026
    month: 9
    day: 29
}
```

### 范围选择（开始/结束，双月历并排）

设 `range: true` 即切换为范围模式：展开时弹出**左右两个并排的月历**（左为开始月、右为其下一个月），**每个月历都有独立的翻月按钮**。在任一日历**第一次点击**确定开始日期（面板保持展开，区间随鼠标悬停实时预览），**第二次点击**不早于开始的日期确定结束并自动收起、派发 `@change`。若第二次点击的日期早于开始日期，则视为重新选取新开始。范围可跨两侧日历、跨任意月份。选定结束后可再次点击输入框重选整段范围。

```qml
DatePicker {
    width: 260px
    height: 36px
    range: true
    placeholder: "选择日期范围"
    @change: "on_date_range_change"
}
```

```rust
#[callback]
async fn on_date_range_change(&mut self, ev: &Event) {
    // ev.value() 形如 "2026-09-01 ~ 2026-09-15"
    info!("[zoo] 日期范围: {:?}", ev.value());
}
```

### 清除已选日期

`clearable: true`（默认关闭）后，**鼠标悬停到输入框上**时，右侧的 📅 会变成一个 `×`：点一下即清空选中值、输入框回到占位文本，并派发一次 **`value` 为空串**的 `@change`。面板展开时不出现 `×`（此时输入框区域的点击专心用于收起面板）；无选中值时也不出现。

范围模式下一次清除会**连起止两段一并清空**；即使只选了开始日期（尚未选结束）也能清。

```qml
DatePicker {
    width: 180px
    height: 32px
    year: 2026
    month: 9
    day: 29
    clearable: true
    @change: "on_date_change"
}
```

```rust
#[callback]
async fn on_date_change(&mut self, ev: &Event) {
    // 选中：Some("2026-09-29")；清除：Some("")
    info!("[zoo] 日期: {:?}", ev.value());
}
```

## DatePicker Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| year | 初始年份（同时决定面板显示年月） | number | — | 当前年 |
| month | 初始月份 | number | 1 ~ 12 | 当前月 |
| day | 初始选中日，设置后输入框显示 `YYYY-MM-DD`（范围模式忽略） | number | 1 ~ 31 | 无（未选中） |
| range | 是否为开始/结束范围选择模式 | boolean | true / false | false |
| clearable | 是否允许清除已选日期（悬停时 📅 变 `×`） | boolean | true / false | false |
| placeholder | 未选择时输入框的占位文本 | string | — | 「请选择日期」/「选择日期范围」 |
| icon | 右侧图标的图片路径（如 `assets/image/date.png`）：非空即用图片替换内置 `📅`；与清除按钮 `×` 共用同一槽位，`×` 出现时仍以 `×` 优先 | string | — | 无（内置 `📅`） |
| icon-size | 上述图片图标的边长（贴着输入框右缘内缩 24px 起画、垂直居中） | length | — | 14px |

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

## DatePicker API

| 方法 | 说明 | 返回 |
|------|------|------|
| `get_selected_date()` | 获取当前选中日期字符串（范围模式为 `开始 ~ 结束`） | `Option<String>` |
| `has_value()` | 是否已有可清除的选中值（范围模式看起止任一端） | `bool` |
| `clear()` | 清空选中值与显示文本（**不动浏览年月**，也不补发 `@change`） | — |
| `is_clear_button_clicked(mx, my)` | 点击是否落在 `×` 上（**不检查悬停**，以便触屏使用） | `bool` |
| `handle_click(mx, my, source_id)` | 处理点击，返回需注册的 Overlay 动作（`Open`/`Close`/`KeepExpanded`/`Clear`/`Ignored`） | `DatePickerClickAction` |
| `handle_mouse_move(mx, my)` | 更新输入框/单元格/月份按钮的悬停状态 | `(bool, bool)` |

## DatePicker Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @change | 选中日期（单选）或确定范围（`range` 模式，且开始与结束均已选定）后收起面板时派发；开启 `clearable` 后点 `×` 清除时也派发 | `&Event`，`value` 为日期串：单选 `YYYY-MM-DD`，范围 `YYYY-MM-DD ~ YYYY-MM-DD`，**清除为空串** |

> 范围模式下，仅选好开始（未选结束）时不派发 `@change`；须待两次点击确定完整区间后一次性派发。
>
> DatePicker 位于 **ScrollView 内容区**时，收起面板的 `@change` 与 `clearable` 清除的空值同样以**该选择器自身的组件 id** 冒泡，
> 与顶层一致（清除走独立的 `DatePickerClickAction::Clear` 分支，不能沿用 Close 的「有值才发」口径）。

::: warning 注意
- 未选中日期时输入框以占位色显示 `年/月`，右侧带 📅 图标；开启 `clearable` 且有值且悬停时，该图标被 `×` 取代（二者同位，不并存）。
- 命中判定**不看悬停**（与 Input 的 `clearable` 同口径），否则触屏设备（不产生 mouse_move）将完全没有清除能力。
- 清除只清 `selected_day` / `range_start` / `range_end` / 显示文本，**不动 `view_*` 浏览年月**：清除后重新展开仍停在上次浏览的月份。
- 面板固定高度 240px；单选模式宽度取 `max(width, 240)`，**范围模式为左右两列并排，总宽为其两倍**。点击面板外区域会收起。
- 范围模式两个日历各自可独立翻月；选定开始后端会自动将右列对齐到开始的下一个月。
- 切换上/下月会清空当前选中（这是 Calendar/DatePicker 的既有语义，与 `clearable` 无关）；仅当月日期可被选中。
- 面板向**下**弹出，需保证下方有足够空间，建议置于 ScrollView/窗口上部时注意裁剪。
:::

## 相关组件

- [Calendar 日历](calendar.md)
- [Input 输入框](input.md)
- [Select 选择器](select.md)
