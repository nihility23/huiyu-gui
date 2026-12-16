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
| `is_editing()` | 是否「焦点内且用户正在编辑」（只读；经 `global_api::peek_widget_by_id::<TextArea, _, _>` 取，见下方提示） |
| `is_readonly` | 只读：拦截键盘输入，不产生 `@input` / `@change` |

::: tip 绑定回灌不会抹掉正在敲的内容
`text: {{…}}` 的绑定重放与单行 `Input` 同口径：本框**聚焦**且**自上一次被接受的推入后又改过内容**时，重放跳过 `text` 覆盖，光标也不被弹到文末；**重新获焦**或推入被接受即解除（失焦不清闩）。让路丢弃的「框 → 模型」回写会在下一轮回调补做；未被拒收的推入才计入送达（拒收则下一轮重试）。完整口径与三道逃生阀（含进程内旁路，原 `HYGUI_INPUT_EDIT_GUARD` 环境变量已固化删除）见 [Input 输入框](input.md) 的「绑定回写的三条框架保证」。

只读查询当前编辑态（不标脏、不逼出重绘）：

```rust
let editing = global_api::peek_widget_by_id::<TextArea, _, _>("msg", |t| t.is_editing());
```
:::

::: tip 「滚到底」的两种写法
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
