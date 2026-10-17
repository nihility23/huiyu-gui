# Chart 图表

## 概述

图表组件（Chart）以数据驱动方式绘制常见统计图，全部在组件内部自包含渲染——只需在 UI 中声明字符串属性，无需任何宿主代码。支持十一种类型：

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

## Chart Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| type | 图表类型 | string | bar / hbar / line / radar / pie / scatter / bar-line / area / donut / gauge / stacked-bar | bar |
| title | 图表标题（顶部居中） | string | — | — |
| categories | 类目轴标签，逗号分隔 | string | — | 空 |
| values | 主数据系列，逗号分隔数值 | string | — | 空 |
| values2 | 第二数据系列（bar-line 折线部分） | string | — | 空 |
| points | 散点坐标 `x,y;x,y`（scatter 专用） | string | — | 空 |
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
- `type` 解析大小写不敏感，`_` 与 `-` 等价（`bar_line`、`barline` 均可）。
- 饼图从正上方起逆时针切分；雷达图顶点自正上方起均分。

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
