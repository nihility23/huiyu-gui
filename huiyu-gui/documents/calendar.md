# Calendar 日历

## 概述

日历（Calendar）以月视图展示日期网格（6 行 × 7 列），支持点击头部左右箭头切换上/下月、点击日期选中、当天高亮、鼠标悬停高亮等交互。它是一个实现了 `Widget` trait 的可视组件，可在 `.ui` 文件中通过 `Calendar` 标签声明。开启 `clearable: true` 后，头部右侧会多出一个 `×` 清除按钮，可一键取消当前选中。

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

### 允许清除选中

`clearable: true`（默认关闭）后，只要当前有选中日期，头部右侧（「下一月」箭头左侧）就会出现 `×`：点它会清空选中并派发一次 **`value` 为空串**的 `@change`；无选中时该位置不存在，点击落到头部空白区不产生任何动作。

```qml
Calendar {
    width: 320px
    height: 300px
    year: 2026
    month: 9
    selected-day: 29
    clearable: true
    @change: "on_date_clear"
}
```

```rust
#[callback]
async fn on_date_clear(&mut self, ev: &Event) {
    // 选中：Some("2026-9-29")；清除：Some("")
    info!("[calendar] 选中日期: {:?}", ev.value());
}
```

## Calendar Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| year | 显示的年份 | number | — | 当前年 |
| month | 显示的月份 | number | 1 ~ 12 | 当前月 |
| selected-day | 初始选中的日期（日） | number | 1 ~ 31 | 无（未选中） |
| first-day-of-week | 每周起始日 | number | 0（周日）/ 1（周一） | 0 |
| clearable | 是否允许清除选中日期（头部右侧出现 `×`） | boolean | true / false | false |

## Calendar API

除 DSL 属性外，运行时可通过 Rust API 操作日历：

| 方法 | 说明 | 返回 |
|------|------|------|
| `prev_month()` / `next_month()` | 切换到上/下个月（切换后清空选中） | — |
| `select_day(day)` | 选中当月指定日期（越界忽略） | — |
| `clear()` | 清空选中日期（**不翻月**，也不补发 `@change`，供事件回调里程序化调用） | — |
| `get_selected_date()` | 获取当前选中日期 | `Option<(year, month, day)>` |
| `handle_click(mx, my)` | 处理点击：命中导航箭头时切月、命中 `×` 时清除，两者均返回 `None`；选中日期时返回该日期 | `Option<(i32, u32, u32)>` |
| `handle_mouse_move(mx, my)` | 更新悬停单元格 | — |
| `is_clear_button_clicked(mx, my)` | 点击是否落在 `×` 上（仅在 `clearable` 且有选中日期时可能为 true） | `bool` |

## Calendar Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @change | 选中某日期时派发（值为 `年-月-日`）；开启 `clearable` 后点 `×` 清除时也派发，值为**空串** | `&Event`，`value` 为日期串或 `""` |

> 日历位于 ScrollView / Tab 页内时，事件会逐层冒泡到宿主并仍以**该日历自身的组件 id** 派发，与顶层一致。

::: warning 注意
- 网格固定 42 格（6×7），不足当月的部分以上月/下月日期填充，填充日期为灰色且不可选中。
- 头部左右各一格为"上一月/下一月"点击热区；月份切换会重置选中日期。这一条**不算用户清除**，不会因此派发空值 `@change`。
- `×` 常驻在「下一月」箭头左侧（不要求悬停才出现）：Calendar 本身就是一个展开的大面板且无控件级 hover，要求悬停反而会让触屏无处可点。
- 单元格高度按 `(height - 头部28 - 星期行22) / 6` 自动计算，建议高度不小于 240px；宽度过窄时头部标题与 `×` 会靠拢，建议不小于 280px。
- 闰年 2 月按 29 天计算，日期天数依月份自动适配。
:::

## 相关组件

- [DatePicker 日期选择器](date_picker.md)
- [Table 表格](table.md)
