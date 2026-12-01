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
