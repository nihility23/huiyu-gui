# Calendar 日历

## 概述

日历（Calendar）以月视图展示日期网格（6 行 × 7 列），支持点击头部左右箭头切换上/下月、点击日期选中、当天高亮、鼠标悬停高亮等交互。它是一个实现了 `Widget` trait 的可视组件，可在 `.ui` 文件中通过 `Calendar` 标签声明。

## 代码演示

### 基础用法

```qml
Calendar {
    width: 320px
    height: 300px
    year: 2026
    month: 9
    selected-day: 29
}
```

### 从周一开始

`first-day-of-week: 1` 让星期列从"一"开始排布（默认 `0` 从周日开始）。

```qml
Calendar {
    width: 320px
    height: 300px
    first-day-of-week: 1
}
```

## Calendar Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| year | 显示的年份 | number | — | 当前年 |
| month | 显示的月份 | number | 1 ~ 12 | 当前月 |
| selected-day | 初始选中的日期（日） | number | 1 ~ 31 | 无（未选中） |
| first-day-of-week | 每周起始日 | number | 0（周日）/ 1（周一） | 0 |

## Calendar API

除 DSL 属性外，运行时可通过 Rust API 操作日历：

| 方法 | 说明 | 返回 |
|------|------|------|
| `prev_month()` / `next_month()` | 切换到上/下个月（切换后清空选中） | — |
| `select_day(day)` | 选中当月指定日期（越界忽略） | — |
| `get_selected_date()` | 获取当前选中日期 | `Option<(year, month, day)>` |
| `handle_click(mx, my)` | 处理点击，命中导航箭头时切月并返回 `None`，选中日期时返回该日期 | `Option<(i32, u32, u32)>` |
| `handle_mouse_move(mx, my)` | 更新悬停单元格 | — |

## Calendar Events

Calendar 自身不派发 DSL 事件；选中结果通过 `get_selected_date()` / `handle_click()` 的返回值获取。

::: warning 注意
- 网格固定 42 格（6×7），不足当月的部分以上月/下月日期填充，填充日期为灰色且不可选中。
- 头部左右各一格为"上一月/下一月"点击热区；月份切换会重置选中日期。
- 单元格高度按 `(height - 头部28 - 星期行22) / 6` 自动计算，建议高度不小于 240px。
- 闰年 2 月按 29 天计算，日期天数依月份自动适配。
:::

## 相关组件

- [DatePicker 日期选择器](date_picker.md)
- [Table 表格](table.md)
