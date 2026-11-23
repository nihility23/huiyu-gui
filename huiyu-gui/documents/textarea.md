# Textarea 文本域

## 概述

文本域（TextArea）用于多行文本输入场景，可通过 `rows` 自动计算高度，支持占位提示、只读与自动换行。

## 代码演示

### 基础用法

```qml
TextArea {
    width: 300px
    rows: 3
    font-size: 14px
    placeholder: "TextArea placeholder"
    @change: "on_textarea_change"
}
```

### 指定初始内容与行高

```qml
TextArea {
    width: 300px
    height: 120px
    value: "Line 1\nLine 2"
    line-height: 22px
    wrap: true            # 超长行自动换行（默认开启）
    readonly: true
}
```

## TextArea Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| placeholder | 占位提示文本 | string | — | — |
| value | 初始内容 | string | — | — |
| rows | 显示行数（设置后按行高自动计算总高度） | number | — | — |
| line-height | 行高 | number (px) | — | — |
| wrap | 是否自动换行 | boolean | true / false | true |
| readonly | 是否只读 | boolean | true / false | false |
| font-size | 文字字号 | number (px) | — | 14 |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| scroll-easing | 滚动渐进（缓动）曲线开关：滚轮/触屏逐格输入补间追及到位 | string | `on` / `off` | `on` |
| scroll-inertia | 惯性（fling）开关：连续滚动松手后按末速度指数衰减滑行 | string | `on` / `off` | `on` |
| scroll-on-set | 程序化改文本（`set_text` / 绑定回灌 `value: {{field}}`）后的视图行为：`keep` 视图原地不动、`end` 写完滚到底、`caret` 写完滚到光标 | string | `caret` / `keep` / `end` | `keep` |

## TextArea Events

`TextArea` 实际派发以下 4 种事件（对照源码 `WidgetRegistry`）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @focus | 点击文本域获得焦点，且此前**未**聚焦时 | 无 value |
| @blur | 失去焦点时 | 无 value |
| @input | 每次文本改变时（键入字符、回车换行、退格/删除/方向键等、IME 上屏） | `event.value` = 当前文本 |
| @change | **失去焦点时**，若内容相对聚焦时发生变化才触发（Element 语义） | `event.value` = 当前文本 |

```qml
TextArea {
    placeholder: "留言…"
    @focus:  "on_ta_focus"
    @blur:   "on_ta_blur"
    @input:  "on_ta_input"
    @change: "on_ta_change"
}
```

::: tip @input 与 @change 的分工（与 Element 一致）
- `@input`：每次文本改变都触发（含回车换行）。
- `@change`：只在**失焦**且内容相对聚焦时发生变化时触发一次；框架在聚焦瞬间快照文本，失焦时比较决定是否派发。
:::

::: warning 注意
- 与单行 `Input` 不同：`TextArea` 的**回车键会插入换行**（不派发提交事件），且**不派发** `@clear` / `@select`。
:::

::: tip 选区与删除
- `Ctrl+A` 全选、`Shift+方向键` / 拖拽选中后，按 `Backspace` / `Delete` 会优先删除**整个选区**（即使光标处于文本首/尾边界）。
- 空选区（起点==终点）不算选中，仍按普通删字符处理。
:::

## 运行时方法（命令式）

| 方法 | 说明 |
|------|------|
| `set_text(&str)` | 运行期设置内容（DSL 中字面 `\n` 会还原为真实换行）。**会把光标移到文末**，但除非配了 `scroll-on-set`，否则**只有该框聚焦时**视图才跟随光标；未聚焦（如焦点在树上时程序化改文本）视图原地不动 |
| `scroll_to_end()` | 无 `render` 上下文的“滚到底”公开入口：借下一帧 `scroll_y.clamp(0, 新 max_scroll)` 精确落到底，内容增长（如末尾追加一行）也能到位 |
| `scroll_to_cursor()` | 无 `render` 上下文的“滚到光标”公开入口：按渲染缓存的软换行可视行跟光标（对中途插入 / 选区跳转同样成立）；缓存未就绪时回退逻辑行近似 |
| `select_all()` | 全选（光标置文本末尾） |
| `insert_char(c)` / `backspace()` / `delete()` | 文本编辑；有非空选区时先删选区，再走边界守卫 |
| `is_readonly` | 只读：拦截键盘输入，不产生 `@input` / `@change` |

::: tip 「滚到底」的两种写法（advice §56）
- **声明式**：给框配 `scroll-on-set: "end"`，每次 `set_text` / 绑定回灌后自动滚到底，无需回调。
- **命令式**：在 `#[callback]` 内 `global_api::with_widget_by_id::<TextArea, _>("id", |ta| ta.scroll_to_end())`（框需写 `id:`）。`Code` / `RichEditor` / `Input` 同形态组件也已提供同名 `scroll_to_end` / `scroll_to_cursor`（`Input` 为单行横向）。二者语义均为“滚到光标”优先；`scroll-on-set` 仅 `TextArea` 提供 DSL 开关。
:::

## 滚动渐进与惯性

TextArea 自带的纵向滚动（鼠标滚轮 / Android 触屏拖动合成的滚轮增量）默认接入与
[ScrollView](scrollview.md) 同一套滚动动画状态机（FOLLOW 追及 + fling 惯性）：

| 交互 | 行为 | 受控开关 |
|------|------|----------|
| 滚轮逐格 / 触屏拖动 | 增量先汇入动画目标，再沿指数平滑曲线追及到位 | `scroll-easing` |
| 连续滚动后松手 | 采样末速度做惯性滑行，按指数衰减自然停下（撞边不反弹） | `scroll-inertia` |
| 拖拽右侧滚动条滑块 | 1:1 直接落位，期间取消并吞弃滚动动画（防叠加 2 倍速） | — |

`scroll-easing: "off"` 与 `scroll-inertia: "off"` 同时关闭时回到旧的「即时落位」行为（每格一步到位，无任何补间）。
滚动上界按渲染实测的内容高度钳制：内容未溢出时滚轮不消费、留给外层页面滚动；嵌套在 ScrollView 内时共用宿主 `scroll-speed` 倍率，由宿主逐帧驱动其滚动动画。

## 文字选区拖拽（框架自动接管）

给 `TextArea` 同时声明 `draggable: true` 与 `drop-target: true`，即可零 `@drop` 代码得到类 IDE 的选区拖拽：

- 选中一段文字后拖到**本框内**别处 = **就地移动**；拖到**另一个**文本框 = **复制插入**到对方光标处（本框不变）。
- 只有按下落在**已有非空选区**内才起拖；落在选区外的按下仍走原生「拖动扩展选区」。该让位判定在顶层按下与
  宿主内容点击（`ScrollView` 内的子件）两条路径都已织入，故包在滚动容器里的 TextArea 同样可拖。
- `readonly` 的框既不被移动也不接受复制插入。

拖拽总线钩子只有 `(x, y)`、无 `render`，故 `TextArea` 在**渲染期**缓存逐可视行的前缀累计像素宽，交互期据此
反算落点光标与选区包围盒（因此拖拽命中依赖该控件至少渲染过一帧）。完整机制见 [拖拽与放置 dragDrop](drag_drop.md)。

## 相关组件

- [代码编辑器 code](code.md)
- [Input 输入框](input.md)
- [Label 文本标签](label.md)
