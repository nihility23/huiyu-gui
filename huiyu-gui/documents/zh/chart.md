# Chart 图表

## 概述

图表组件（Chart）以数据驱动方式绘制常见统计图，全部在组件内部自包含渲染——只需在 UI 中声明字符串属性，无需任何宿主代码。支持十九种类型：

| type | 说明 |
|------|------|
| bar | 柱状图（垂直条形） |
| hbar | 条形统计图（水平条形） |
| line | 折线统计图 |
| radar | 雷达图 |
| pie | 饼图 |
| scatter | 散点图 |
| bar-line | 柱状图与折线叠加图 |
| area | 面积图（折线+下方填充区域） |
| donut | 环形图（中空饼图，支持中心文字） |
| gauge | 仪表盘（270°弧形指示器） |
| stacked-bar | 堆叠柱状图（多系列叠加） |
| rose | 玫瑰图（等角扇区、半径随值变化，即南丁格尔图） |
| funnel | 漏斗图（梯形层叠转化漏斗，右侧图例含占首层百分比） |
| heatmap | 热力图（`matrix` 矩阵数据色阶网格） |
| waterfall | 瀑布图（增减量逐段累计的浮动条形，支持负值） |
| bubble | 气泡图（散点坐标 + 第三维尺寸映射气泡面积） |
| kline | K线图/蜡烛图（`matrix` 每行 4 列 open/close/low/high，红涨绿跌） |
| stacked-area | 堆叠面积图（values + values2 两系列纵向堆叠填充） |
| percent-bar | 百分比堆叠柱（values + values2 每柱归一 100%） |

## 代码演示

### 柱状图

`categories` 为类目轴标签，`values` 为逗号分隔数值，两者按序对应。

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

### 条形统计图（水平）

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

左侧类目列默认固定 64px。类目文字较长时声明 `label-width` 进入「列宽可配」模式：
类目列宽按给定像素、右对齐、超宽自动省略号截断，刻度固定 5 段居中，并支持底部单系列图例
（图例名取 `names` 首项）；轴上限按 5 的整数倍向上取整（`max-value` 可覆盖）。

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

### 折线统计图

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

### 雷达图

类目不少于 3 项；数值按 `max-value`（或数据自动规整上限）折算半径。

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

### 饼图

按 `values` 占比切分扇区，右侧自动生成"类目 百分比"图例。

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

### 散点图

`points` 声明坐标对（`x,y` 以 `;` 分隔）；缺省时退化为 `values` 的 序号-数值 散点。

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

### 柱状图与折线叠加图

柱体取 `values`，折线取 `values2`（共用数值轴与类目中心），右上角显示双系列图例。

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

声明 `line-values` 后进入**多组柱 + 折线**模式：`values` ~ `values4`（或别名 `b1` ~ `b4`）是柱系列，
`line-values` 是叠加折线，全部共用同一数值轴。此时左右两侧都标刻度、网格分 5 段、图例移到底部居中
（柱=色块、折线=线段+圆点），系列名取 `bar-names`（其次 `series-name*`）。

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

### 面积图

折线图变体，线下方填充半透明色区域，强调趋势累计量。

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

### 环形图

饼图变体，中心填充背景色形成空洞。可经 `center-text` 显示中心标签（缺省显示总和）。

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

### 仪表盘

270° 弧形指示器，`values` 首项为当前值，`gauge-min`/`gauge-max` 配置量程。中心自动显示百分比或自定义 `center-text`。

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

### 堆叠柱状图

两个数据系列堆叠在同一柱体中，`values` 为底系列，`values2` 为顶系列。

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

声明 `names`（或 `bar-names`）、或用到第 3/4 段（`s3` / `s4`）时切到 **N 段堆叠**口径：
段数按最后一个非空槽位定（2 ~ 4 段），**每段柱内各自标数值**（段高不足 16px 不标），
图例名取 `names` 且移到底部居中；柱高按各段之和归一，柱顶高度即总数。
未声明 `names` 的两段图仍走旧口径（柱顶标总数 + 右上角双系列图例）。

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

### 玫瑰图

饼图变体：扇区**等角**切分，半径随数值变化（Nightingale 图）。图例按输入顺序对应各扇区。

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

### 漏斗图

梯形层叠：每层顶宽 ∝ 当前值、底宽 ∝ 下一值（末层收口）；右侧图例额外显示占首层百分比（转化率语义）。类目与数值按输入序即为漏斗层级序。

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

### 热力图

`matrix` 声明矩阵数据：行以 `;` 分隔、行内数值以 `,` 分隔；颜色为 `colors` 首色按数值归一化的浅→深色阶。列标签用 `categories`，行标签用 `categories-y`（缺省自动编号 R1..Rn）。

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

### 瀑布图

`values` 为逐段**增减量**（可为负），从 0 基线逐段累计：正增量主色、负增量红色，段间以衔接线连通，末段终点绘制累计值延伸线。数值轴自动扩展至负值区间并绘 0 基线。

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

### 气泡图

与散点图同坐标系，`points` 声明坐标、`bubble-size` 声明第三维尺寸（按序对应）；**气泡面积正比于尺寸值**（半径 ∝ sqrt），大气泡先绘避免遮挡小气泡；不写 `bubble-size` 时缺省用 y 值作尺寸。`show-value` 开启时仅在气泡足够大时在中心标注尺寸值。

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

### K线图（蜡烛图）

复用 `matrix` 数据通道：每行 4 列 **open,close,low,high**（不足 4 列的行跳过），`categories` 作时间轴标签。涨（close≥open）红色、跌绿色（A 股惯例），`colors` 前两项可覆盖涨跌色；数值轴按实际 [low, high] 范围 ±8% 留白（不做 nice 规整以免压缩蜡烛体）；槽宽≥30px 时在蜡烛上方标注收盘价。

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

### 堆叠面积图

`values` 为底系列（基线→v1 线填充），`values2` 为顶系列（v1 线→v1+v2 线填充），顶部标注总量，右上角双系列图例。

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

### 百分比堆叠柱

与堆叠柱同数据模型（`values` + `values2`），但每柱归一为 100%、Y 轴固定 0-100 量程，段内白字标注百分比（段高不足 16px 自动省略）。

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

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| type | 图表类型 | string | bar / hbar / line / radar / pie / scatter / bar-line / area / donut / gauge / stacked-bar / rose / funnel / heatmap / waterfall / bubble / kline / stacked-area / percent-bar | bar |
| title | 图表标题（顶部居中） | string | — | — |
| categories | 类目轴标签，逗号分隔（heatmap 时为列标签） | string | — | 空 |
| values | 主数据系列，逗号分隔数值（waterfall 时为增减量，可负） | string | — | 空 |
| values2 | 第二数据系列（bar-line 折线部分；stacked-bar / stacked-area / percent-bar 顶系列；多组柱时是第 2 组） | string | — | 空 |
| values3 | 第三数据系列（line 三线叠加；stacked-bar 第 3 段；多组柱第 3 组） | string | — | 空 |
| values4 | 第四数据系列（stacked-bar 第 4 段；多组柱第 4 组） | string | — | 空 |
| b1 ~ b4 | 多组柱的系列槽位别名，等价 `values` ~ `values4`（bar-line 用） | string | — | 空 |
| s1 ~ s4 | 堆叠段的槽位别名，等价 `values` ~ `values4`（stacked-bar 用） | string | — | 空 |
| bar-names / names | 系列名列表，逗号分隔、按系列序（多组柱图例 / 堆叠段图例；优先于 `series-name*`） | string | — | 系列N |
| bar-colors | 多组柱的系列色，等价 `colors` | string | 颜色值 | 调色板 |
| line-values | 叠加折线数值：声明后 bar-line 进入「多组柱 + 折线」模式 | string | — | 空 |
| line-name | 叠加折线名称（图例） | string | — | 折线 |
| line-color | 叠加折线颜色 | string | 颜色值 | #E6A23C |
| label-width | 横向条形图左侧类目列宽（px）：声明后启用「列宽可配」模式 | number | — | 0（固定 64px 旧口径） |
| points | 散点/气泡坐标 `x,y;x,y`（scatter / bubble 用） | string | — | 空 |
| bubble-size | 气泡第三维尺寸，逗号分隔（bubble 专用，按序对应 points） | string | — | 空（缺省用 y 值） |
| matrix | 矩阵数据 `行;行`，行内 `值,值`（heatmap 色阶矩阵；kline 每行 open,close,low,high） | string | — | 空 |
| categories-y | 热力图行标签，逗号分隔（缺省自动编号） | string | — | 空 |
| colors | 系列色，逗号分隔颜色值，循环取用 | string | 颜色值 | Element 风格 8 色调色板 |
| background-color | 图表背景色 | string | 颜色值 | #ffffff |
| max-value | 数值轴上限覆盖 | number | — | 按数据自动规整 |
| series-name | 主系列名（图例） | string | — | 柱状 |
| series-name2 | 第二系列名（图例） | string | — | 折线 |
| show-value | 是否显示数据点数值文本 | boolean | true / false | true |
| value-position | 数值标签位置（详见下文） | string | outside / inside | outside |
| center-text | 环形图/仪表盘中心文字 | string | — | — |
| gauge-min | 仪表盘最小值 | number | — | 0 |
| gauge-max | 仪表盘最大值 | number | — | 100 |

说明：

- 数值轴上限自动规整到 1/2/5×10ⁿ 刻度，网格分 4 格；类目过密时 X 轴标签自动抽稀。
  「多组柱 + 折线」/ N 段堆叠柱 / `label-width` 横向条形这三条口径例外：它们沿用整量级取整
  （`⌈max/10^⌊lg max⌋⌉·10^⌊lg max⌋`，如 980→1000）与 5 段网格，与各自原型图一致。
- `type` 解析大小写不敏感，`_` 与 `-` 等价（`bar_line`、`barline` 均可）；别名：`nightingale`/`polar-bar`→rose、`heat`→heatmap、`doughnut`/`ring`→donut、`meter`/`dial`→gauge、`stackbar`/`stacked`→stacked-bar、`dot`→scatter、`bubbles`→bubble、`candlestick`/`candle`/`k`→kline、`areastack`/`area-stacked`→stacked-area、`percentage`/`percent`/`percent-stacked-bar`→percent-bar。
- 饼图从正上方起逆时针切分；雷达图顶点自正上方起均分。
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

## 数值显示（show-value / value-position）

所有图表类型均可经 `show-value` 开关在数据标记旁显示实际数值。`value-position` 配置位置：

| value-position | 柱状图 bar / bar-line | 条形图 hbar | 饼图 pie | 折线 / 雷达 / 散点 |
|------|------|------|------|------|
| outside | 柱顶上方 | 条右端外侧 | 弧缘外 | 数据点上方 |
| inside | 柱体内部顶端（白字） | 条内部右端（白字） | 扇面内部（白字） | 同 outside（内侧无意义） |

- `inside` 用于柱体/条形/扇区等面积型标记；当柱高或条长不足以容纳文本时，自动退化为外侧显示，避免数值被裁切。
- 内侧数值以白色文本绘制，与系列填充色形成对比；`value-position` 解析大小写不敏感，`inside`/`inner`/`in` 均视为内侧，其余为外侧。
- 散点、折线等点型标记不区分内外侧，数值统一显示在标记上方；数据点密集时可设 `show-value: false` 关闭以避免拥挤。

```qml
// 数值置于柱体里面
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

## Chart Methods（Rust 侧动态更新）

数据系列支持 `{{}}` 绑定与运行期整体替换（`set_attr` 触发重绘）：

```rust
// 在回调中刷新数据
reg.set_widget_attr(widget_id, "values", "80,120,95,140");
reg.set_widget_attr(widget_id, "categories", "一,二,三,四");
```

## 相关组件

- [Canvas 画布](canvas.md)
- [Progress 进度条](progress.md)
