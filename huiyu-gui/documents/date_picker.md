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
