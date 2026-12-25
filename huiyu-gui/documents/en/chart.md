# Chart

## Overview

The Chart component renders common statistical charts in a data-driven way, fully self-contained inside the component — just declare string attributes in the UI, no host code needed. It supports nineteen types:

| type | Description |
|------|------|
| bar | Bar chart (vertical bars) |
| hbar | Horizontal bar chart |
| line | Line chart |
| radar | Radar chart |
| pie | Pie chart |
| scatter | Scatter plot |
| bar-line | Bar + line overlay chart |
| area | Area chart (line + filled region below) |
| donut | Donut chart (hollow pie, supports center text) |
| gauge | Gauge (270° arc indicator) |
| stacked-bar | Stacked bar chart (multi-series stacking) |
| rose | Rose chart (equal-angle sectors, radius varies by value; Nightingale chart) |
| funnel | Funnel chart (trapezoid stacked conversion funnel; right legend shows share of first stage) |
| heatmap | Heatmap (color-scale grid from `matrix` data) |
| waterfall | Waterfall chart (floating bars accumulating per-segment deltas, supports negatives) |
| bubble | Bubble chart (scatter coords + third dimension mapped to bubble area) |
| kline | K-line / candlestick chart (`matrix` rows of 4: open/close/low/high; up=red, down=green) |
| stacked-area | Stacked area chart (values + values2 stacked vertically with fills) |
| percent-bar | Percent stacked bar (values + values2 normalized to 100% per bar) |

## Code Demo

### Bar Chart

`categories` holds category-axis labels and `values` holds comma-separated numbers; they correspond in order.

```qml
Chart {
    type: "bar"
    title: "季度销售额"
    categories: "一季度,二季度,三季度,四季度"
    values: "120,200,150,230"
    width: 430px
    height: 260px
}
```

### Horizontal Bar Chart

```qml
Chart {
    type: "hbar"
    title: "编程语言热度"
    categories: "Java,Rust,Go,Python,C++"
    values: "85,72,64,90,58"
    width: 430px
    height: 260px
}
```

The left category column is fixed at 64px by default. For long category text, declare `label-width` to enter the "configurable column width" mode: the category column takes the given pixel width, is right-aligned, truncates with an ellipsis when too wide, keeps 5 centered ticks, and supports a bottom single-series legend (legend name from the first `names` entry); the axis upper bound rounds up to a multiple of 5 (`max-value` may override).

```qml
Chart {
    type: "hbar"
    title: "危急值类型统计"
    categories: "提示严重的电解质紊乱,提示急性心肌梗死,提示心室颤动"
    values: "18,12,9"
    names: "危急患者数"
    colors: "#409EFF"
    label-width: 240
    width: 876px
    height: 300px
}
```

### Line Chart

```qml
Chart {
    type: "line"
    title: "月度访问量"
    categories: "1月,2月,3月,4月,5月,6月"
    values: "320,450,380,520,480,610"
    width: 876px
    height: 260px
}
```

### Radar Chart

At least 3 categories; values map to radius via `max-value` (or an auto-normalized upper bound).

```qml
Chart {
    type: "radar"
    title: "能力评估"
    categories: "研发,市场,运维,策划,测试,运营"
    values: "90,65,80,72,88,76"
    width: 430px
    height: 280px
}
```

### Pie Chart

Sectors are split by `values` proportions; a "category percentage" legend is generated on the right automatically.

```qml
Chart {
    type: "pie"
    title: "内容消费占比"
    categories: "短视频,长视频,直播,游戏,其他"
    values: "35,25,18,15,7"
    width: 430px
    height: 280px
}
```

### Scatter Plot

`points` declares coordinate pairs (`x,y` separated by `;`); when omitted it degrades to index-value scatter of `values`.

```qml
Chart {
    type: "scatter"
    title: "投入-产出样本分布"
    points: "5,12;8,24;11,18;14,32;17,28;20,45;23,38"
    series-name: "样本点"
    width: 876px
    height: 260px
}
```

### Bar + Line Overlay Chart

Bars take `values`, the line takes `values2` (sharing the value axis and category centers); a two-series legend shows at the top-right.

```qml
Chart {
    type: "bar-line"
    title: "销售额与增长趋势"
    categories: "1月,2月,3月,4月,5月,6月"
    values: "300,400,350,500,460,560"
    values2: "230,280,340,390,450,520"
    series-name: "销售额"
    series-name2: "趋势"
    colors: "#409EFF,#E6A23C"
    width: 876px
    height: 280px
}
```

Declaring `line-values` switches to **multi-group bars + line** mode: `values` ~ `values4` (or aliases `b1` ~ `b4`) are bar series, `line-values` is the overlaid line, all sharing one value axis. In this mode both sides show ticks, the grid splits into 5 segments, and the legend moves to the bottom center (bars = color blocks, line = segment + dot); series names come from `bar-names` (falling back to `series-name*`).

```qml
Chart {
    type: "bar-line"
    categories: "心内科,呼吸科,消化科,神经内科,急诊科"
    bar-names: "小于30min,30-60min,1-2h,大于2h"
    bar-colors: "#4C8BF5,#5AC8C8,#5CB85C,#F0826B"
    b1: "320,480,260,540,610"
    b2: "210,300,180,400,350"
    b3: "90,160,60,120,200"
    b4: "30,60,20,40,80"
    line-name: "平均时长"
    line-color: "#E6A23C"
    line-values: "260,410,190,460,520"
    show-value: true
    width: 876px
    height: 400px
}
```

### Area Chart

A line-chart variant that fills a translucent region below the line, emphasizing cumulative trends.

```qml
Chart {
    type: "area"
    title: "日活用户趋势"
    categories: "周一,周二,周三,周四,周五,周六,周日"
    values: "1200,1500,1380,1720,1650,2100,1980"
    series-name: "日活"
    width: 876px
    height: 260px
}
```

### Donut Chart

A pie variant: the center is filled with the background color, forming a hole. A center label can be shown via `center-text` (defaults to the total sum).

```qml
Chart {
    type: "donut"
    title: "收入构成"
    categories: "会员,广告,电商,其他"
    values: "40,30,20,10"
    center-text: "收入占比"
    width: 430px
    height: 280px
}
```

### Gauge

A 270° arc indicator; the first `values` entry is the current value, with `gauge-min`/`gauge-max` configuring the range. The center shows a percentage or a custom `center-text` automatically.

```qml
Chart {
    type: "gauge"
    title: "完成率"
    values: "72"
    gauge-min: 0
    gauge-max: 100
    center-text: "72%"
    colors: "#67C23A"
    width: 430px
    height: 280px
}
```

### Stacked Bar Chart

Two data series stacked in the same bar: `values` is the bottom series and `values2` the top series.

```qml
Chart {
    type: "stacked-bar"
    title: "各季度产品线销售额"
    categories: "Q1,Q2,Q3,Q4"
    values: "120,180,150,220"
    values2: "80,100,90,130"
    series-name: "产品A"
    series-name2: "产品B"
    show-value: true
    width: 876px
    height: 280px
}
```

Declaring `names` (or `bar-names`), or using the 3rd/4th segments (`s3` / `s4`), switches to the **N-segment stacked** mode: the segment count is determined by the last non-empty slot (2–4 segments), **each segment is labeled with its own value inside the bar** (segments shorter than 16px are not labeled), the legend name comes from `names` and moves to the bottom center; bar height is normalized by the sum of segments, and the bar top height is the total.
Two-segment charts without `names` keep the old mode (total at bar top + top-right two-series legend).

```qml
Chart {
    type: "stacked-bar"
    categories: "张医生,李医生,王医生,赵医生"
    names: "优,良,差,未评级"
    colors: "#409EFF,#F7BA2A,#F56C6C,#C0C4CC"
    s1: "120,90,160,70"
    s2: "80,110,60,90"
    s3: "30,20,40,10"
    s4: "10,15,5,20"
    show-value: true
    width: 876px
    height: 360px
}
```

### Rose Chart

A pie variant: sectors are split at **equal angles** with radius varying by value (Nightingale chart). The legend maps to sectors in input order.

```qml
Chart {
    type: "rose"
    title: "渠道销售额玫瑰图"
    categories: "直营,加盟,电商,团购,其他"
    values: "420,280,560,190,120"
    width: 430px
    height: 280px
}
```

### Funnel Chart

Trapezoid stacking: each layer's top width ∝ current value and bottom width ∝ next value (the last layer tapers to a point); the right legend additionally shows the percentage of the first stage (conversion-rate semantics). Categories and values map to funnel stages in input order.

```qml
Chart {
    type: "funnel"
    title: "用户转化漏斗"
    categories: "访问,注册,激活,付费,复购"
    values: "10000,6200,3800,1500,680"
    width: 430px
    height: 280px
}
```

### Heatmap

`matrix` declares matrix data: rows separated by `;`, values within a row separated by `,`; color is a light→dark scale from `colors`' first color normalized by value. Column labels use `categories`, row labels use `categories-y` (defaults to auto-numbering R1..Rn).

```qml
Chart {
    type: "heatmap"
    title: "一周时段活跃度"
    categories: "周一,周二,周三,周四,周五,周六,周日"
    categories-y: "上午,下午,晚上"
    matrix: "12,18,9,15,22,30,26;28,32,25,30,38,55,49;45,52,40,48,60,85,78"
    colors: "#409EFF"
    width: 876px
    height: 240px
}
```

### Waterfall Chart

`values` holds per-segment **deltas** (may be negative), accumulated from a 0 baseline segment by segment: positive deltas use the main color, negative deltas red; segments are connected by linking lines, and the last segment draws an extension line to the cumulative total. The value axis auto-expands to cover negative ranges and draws a 0 baseline.

```qml
Chart {
    type: "waterfall"
    title: "年度收支变动瀑布图"
    categories: "期初余额,营收,成本,投资,费用"
    values: "500,320,-180,90,-60"
    colors: "#409EFF"
    width: 876px
    height: 280px
}
```

### Bubble Chart

Same coordinate system as scatter; `points` declares coordinates and `bubble-size` declares the third dimension (corresponding in order); **bubble area is proportional to the size value** (radius ∝ sqrt). Larger bubbles are drawn first to avoid covering smaller ones; without `bubble-size`, the y value is used as the size by default. With `show-value` enabled, the size value is labeled at the center only when the bubble is large enough.

```qml
Chart {
    type: "bubble"
    title: "城市消费能力分布"
    points: "8,22;14,35;20,18;27,42;33,30;40,52"
    bubble-size: "120,340,80,520,260,680"
    series-name: "样本气泡"
    width: 876px
    height: 280px
}
```

### K-line (Candlestick) Chart

Reuses the `matrix` data channel: each row has 4 columns — **open,close,low,high** (rows with fewer than 4 columns are skipped); `categories` serve as time-axis labels. Up (close≥open) is red and down is green (A-share convention); the first two `colors` entries may override the up/down colors; the value axis pads the actual [low, high] range by ±8% (no nice-rounding, to avoid compressing candle bodies); when slot width ≥ 30px, the close price is labeled above the candle.

```qml
Chart {
    type: "kline"
    title: "某股日线"
    categories: "09-01,09-02,09-05,09-06"
    matrix: "10.2,10.8,10.0,11.0;10.8,10.5,10.2,11.1;10.5,11.4,10.4,11.6;11.4,11.2,10.8,11.8"
    width: 876px
    height: 280px
}
```

### Stacked Area Chart

`values` is the bottom series (baseline→v1 line fill), `values2` the top series (v1 line→v1+v2 line fill); the total is labeled at the top and a two-series legend shows at the top-right.

```qml
Chart {
    type: "stacked-area"
    title: "渠道流量堆叠趋势"
    categories: "1月,2月,3月,4月,5月,6月"
    values: "320,450,380,520,480,610"
    values2: "180,220,260,240,300,340"
    series-name: "自然流量"
    series-name2: "付费流量"
    width: 430px
    height: 260px
}
```

### Percent Stacked Bar

Same data model as stacked bar (`values` + `values2`), but each bar is normalized to 100% with a fixed 0–100 Y-axis range; percentages are labeled in white inside segments (skipped when a segment is shorter than 16px).

```qml
Chart {
    type: "percent-bar"
    title: "季度收入结构占比"
    categories: "Q1,Q2,Q3,Q4"
    values: "120,180,150,220"
    values2: "80,100,90,130"
    series-name: "线上"
    series-name2: "线下"
    width: 430px
    height: 260px
}
```

## Chart Attributes

| Attribute | Description | Type | Options | Default |
|------|------|------|--------|--------|
| type | Chart type | string | bar / hbar / line / radar / pie / scatter / bar-line / area / donut / gauge / stacked-bar / rose / funnel / heatmap / waterfall / bubble / kline / stacked-area / percent-bar | bar |
| title | Chart title (top center) | string | — | — |
| categories | Category-axis labels, comma-separated (column labels for heatmap) | string | — | empty |
| values | Primary data series, comma-separated numbers (deltas, may be negative, for waterfall) | string | — | empty |
| values2 | Second data series (bar-line's line; top series of stacked-bar / stacked-area / percent-bar; 2nd bar group in multi-group mode) | string | — | empty |
| values3 | Third data series (line 3-line overlay; stacked-bar 3rd segment; 3rd bar group) | string | — | empty |
| values4 | Fourth data series (stacked-bar 4th segment; 4th bar group) | string | — | empty |
| b1 ~ b4 | Multi-group bar series slot aliases, equivalent to `values` ~ `values4` (bar-line) | string | — | empty |
| s1 ~ s4 | Stacked segment slot aliases, equivalent to `values` ~ `values4` (stacked-bar) | string | — | empty |
| bar-names / names | Series name list, comma-separated, in series order (multi-group bar / stacked-segment legends; takes priority over `series-name*`) | string | — | SeriesN |
| bar-colors | Multi-group bar series colors, equivalent to `colors` | string | colors | palette |
| line-values | Overlay line values: declaring it switches bar-line to "multi-group bars + line" mode | string | — | empty |
| line-name | Overlay line name (legend) | string | — | 折线 |
| line-color | Overlay line color | string | colors | #E6A23C |
| label-width | Horizontal bar chart left category column width (px): declares "configurable column width" mode | number | — | 0 (fixed 64px legacy) |
| points | Scatter/bubble coordinates `x,y;x,y` (scatter / bubble) | string | — | empty |
| bubble-size | Bubble third-dimension sizes, comma-separated (bubble only, matches points in order) | string | — | empty (defaults to y values) |
| matrix | Matrix data `row;row`, values `,`-separated within rows (heatmap color matrix; kline rows of open,close,low,high) | string | — | empty |
| categories-y | Heatmap row labels, comma-separated (auto-numbered by default) | string | — | empty |
| colors | Series colors, comma-separated, cycled | string | colors | Element-style 8-color palette |
| background-color | Chart background color | string | colors | #ffffff |
| max-value | Value-axis upper-bound override | number | — | auto-normalized from data |
| series-name | Primary series name (legend) | string | — | 柱状 |
| series-name2 | Second series name (legend) | string | — | 折线 |
| show-value | Whether to show data value labels | boolean | true / false | true |
| value-position | Value label position (see below) | string | outside / inside | outside |
| center-text | Donut/gauge center text | string | — | — |
| gauge-min | Gauge minimum | number | — | 0 |
| gauge-max | Gauge maximum | number | — | 100 |

Notes:

- The value-axis upper bound auto-normalizes to 1/2/5×10ⁿ ticks with a 4-segment grid; X-axis labels thin automatically when categories get too dense.
  Three modes are exceptions — "multi-group bars + line" / N-segment stacked bars / `label-width` horizontal bars: they keep the whole-magnitude rounding
  (`⌈max/10^⌊lg max⌋⌉·10^⌊lg max⌋`, e.g. 980→1000) and a 5-segment grid, matching their prototype charts.
- `type` parsing is case-insensitive, and `_` equals `-` (`bar_line`, `barline` both work); aliases: `nightingale`/`polar-bar`→rose, `heat`→heatmap, `doughnut`/`ring`→donut, `meter`/`dial`→gauge, `stackbar`/`stacked`→stacked-bar, `dot`→scatter, `bubbles`→bubble, `candlestick`/`candle`/`k`→kline, `areastack`/`area-stacked`→stacked-area, `percentage`/`percent`/`percent-stacked-bar`→percent-bar.
- Pie sectors split counterclockwise from the top; radar vertices are evenly distributed starting from the top.

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `id` | DSL identifier for imperative lookup | string | — |
| `name` | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | Minimum size | number (px) | 0 |
| `max-width / max-height` | Maximum size | number (px) | — |
| `margin` | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | Visibility (instance retained) | boolean | true |
| `hidden` | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `Case / When / Else` | Component-form conditional branches, desugared into hidden at parse time | expression | — |
| `background / background-color` | Background colour / gradient (quote gradient values) | string | theme |
| `color` | Foreground / text colour | string | theme |
| `font-size` | Font size | number (px) | theme |
| `font-family` | Font family | string | theme |
| `font-weight` | Font weight | string | normal |
| `line-height` | Line height | number | — |
| `border` | Border shorthand: width + style + colour | string | — |
| `border-width` | Border width | number (px) | — |
| `border-color` | Border colour (quote gradient values) | string | — |
| `border-radius` | Corner radius | number (px) | 0 |
| `box-shadow` | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | Whether draggable | boolean | false |
| `drop-target` | Whether acts as a drop target | boolean | false |
| `elide` | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | Whether in Tab focus chain | boolean | per component |
| `tab-index` | Focus order overriding tree order | number | — |
| `accessible-name` | Accessibility name | string | — |
| `accessible-role` | Accessibility role | string | — |
| `accessible-hidden` | Hide from accessibility tree | boolean | false |
| `action` | Declarative action reference key (action id) | string | — |
| `stop-propagation` | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | Per-side padding, overrides padding shorthand | number (px) | 0 |

## Value Display (show-value / value-position)

All chart types can show actual values next to data markers via `show-value`. `value-position` configures the position:

| value-position | bar / bar-line | hbar | pie | line / radar / scatter |
|------|------|------|------|------|
| outside | Above the bar top | Outside the bar's right end | Outside the arc edge | Above the data point |
| inside | Inside the bar top (white text) | Inside the bar's right end (white text) | Inside the sector (white text) | Same as outside (inside is meaningless) |

- `inside` applies to area-shaped markers such as bars and sectors; when bar height or bar length cannot fit the text, it automatically falls back to the outside position to avoid clipping.
- Inside values are drawn as white text for contrast with the series fill color; `value-position` parsing is case-insensitive — `inside`/`inner`/`in` all mean inside, anything else means outside.
- Point-shaped markers such as scatter and line do not distinguish inside/outside; values are always shown above the marker. With dense data points, set `show-value: false` to avoid clutter.

```qml
// Place values inside the bars
Chart {
    type: "bar"
    title: "季度销售额（柱内）"
    categories: "一季度,二季度,三季度,四季度"
    values: "120,200,150,230"
    show-value: true
    value-position: "inside"
    width: 430px
    height: 260px
}
```

## Chart Methods (Rust-Side Dynamic Updates)

Data series support `{{}}` bindings and runtime full replacement (`set_attr` triggers a redraw):

```rust
// Refresh data in a callback
reg.set_widget_attr(widget_id, "values", "80,120,95,140");
reg.set_widget_attr(widget_id, "categories", "一,二,三,四");
```

## Related Components

- [Canvas](canvas.md)
- [Progress](progress.md)
