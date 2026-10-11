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

## DatePicker Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| year | 初始年份（同时决定面板显示年月） | number | — | 当前年 |
| month | 初始月份 | number | 1 ~ 12 | 当前月 |
| day | 初始选中日，设置后输入框显示 `YYYY-MM-DD`（范围模式忽略） | number | 1 ~ 31 | 无（未选中） |
| range | 是否为开始/结束范围选择模式 | boolean | true / false | false |
| placeholder | 未选择时输入框的占位文本 | string | — | 「请选择日期」/「选择日期范围」 |

## DatePicker API

| 方法 | 说明 | 返回 |
|------|------|------|
| `get_selected_date()` | 获取当前选中日期字符串（范围模式为 `开始 ~ 结束`） | `Option<String>` |
| `handle_click(mx, my)` | 处理点击：展开/收起面板、切月、选中日期，返回状态是否变化 | `bool` |
| `handle_mouse_move(mx, my)` | 更新输入框/单元格/月份按钮的悬停状态 | `bool` |

## DatePicker Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @change | 选中日期（单选）或确定范围（`range` 模式，且开始与结束均已选定）后收起面板时派发 | `&Event`，`value` 为日期串：单选 `YYYY-MM-DD`；范围 `YYYY-MM-DD ~ YYYY-MM-DD` |

> 范围模式下，仅选好开始（未选结束）时不派发 `@change`；须待两次点击确定完整区间后一次性派发。

::: warning 注意
- 未选中日期时输入框以占位色显示 `年/月`，右侧带 📅 图标。
- 面板固定高度 240px；单选模式宽度取 `max(width, 240)`，**范围模式为左右两列并排，总宽为其两倍**。点击面板外区域会收起。
- 范围模式两个日历各自可独立翻月；选定开始后端会自动将右列对齐到开始的下一个月。
- 切换上/下月会清空当前选中；仅当月日期可被选中。
- 面板向**下**弹出，需保证下方有足够空间，建议置于 ScrollView/窗口上部时注意裁剪。
:::

## 相关组件

- [Calendar 日历](calendar.md)
- [Input 输入框](input.md)
- [Select 选择器](select.md)
