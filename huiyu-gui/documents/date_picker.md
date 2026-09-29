# DatePicker 日期选择器

## 概述

日期选择器（DatePicker）由一个输入框和一个弹出日历面板组成：点击输入框展开面板，面板内可切换月份并点选日期，选中后输入框以 `YYYY-MM-DD` 格式显示，面板自动收起。它实现了 `Widget` trait，可通过 `.ui` 文件的 `DatePicker` 标签声明。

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

## DatePicker Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| year | 初始年份（同时决定面板显示年月） | number | — | 当前年 |
| month | 初始月份 | number | 1 ~ 12 | 当前月 |
| day | 初始选中日，设置后输入框显示 `YYYY-MM-DD` | number | 1 ~ 31 | 无（未选中） |

## DatePicker API

| 方法 | 说明 | 返回 |
|------|------|------|
| `get_selected_date()` | 获取当前选中日期字符串 | `Option<String>`（`"YYYY-MM-DD"`） |
| `handle_click(mx, my)` | 处理点击：展开/收起面板、切月、选中日期，返回状态是否变化 | `bool` |
| `handle_mouse_move(mx, my)` | 更新输入框/单元格/月份按钮的悬停状态 | `bool` |

## DatePicker Events

DatePicker 不派发 DSL 事件；选中结果通过 `get_selected_date()` 读取。

::: warning 注意
- 未选中日期时输入框以占位色显示 `年/月`，右侧带 📅 图标。
- 面板固定高度 240px，宽度取 `max(width, 240)`；点击面板外区域会收起。
- 切换上/下月会清空当前选中；仅当月日期可被选中。
- 面板向**下**弹出，需保证下方有足够空间，建议置于 ScrollView/窗口上部时注意裁剪。
:::

## 相关组件

- [Calendar 日历](calendar.md)
- [Input 输入框](input.md)
- [Select 选择器](select.md)
