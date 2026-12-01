# BehaviorAnimation 行为联动动画

## 概述

行为联动动画（BehaviorAnimation）声明式地把**驱动源控件**的某个采集量（滚动偏移 / 值 / 位置）经
「区间映射 + 缓动曲线」实时驱动**目标控件**的某个属性（高度 / 宽度 / 位置 / 透明度）。

它是**非可视组件**：自身不渲染任何内容，`render()` 为空，其 `x/y/width/height` 无视觉意义。
与 PropertyAnimation 的「时间驱动」不同，BehaviorAnimation 是**每帧轮询**驱动——帧同步时读取源控件
当前值 → 映射 → 应用到目标控件（仅当映射结果较上次变化超过 0.01 才标脏，避免无谓全量重绘）。

典型场景：`ScrollView` 的纵向滚动偏移驱动顶栏高度折叠（`scroll-y 0..200 → header height 120..48`）。

映射公式：

```
t = clamp((source_val - s0) / (s1 - s0), 0, 1)
target_val = t0 + curve(t) * (t1 - t0)
```

其中 `source-range = [s0, s1]`、`target-range = [t0, t1]`、`curve` 为缓动曲线（默认 `linear`）。
源值超出 `[s0,s1]` 会被钳制到端点；`target-range` 允许反向（如 `120..48`，源增大时目标减小）。

## 位置与生效区域（重点）

BehaviorAnimation 靠 **binding 名（控件的 `id`）** 解析 `source` 与 `target`，而框架里存在**两套并存的
驱动引擎**，各自只能看见自己作用域内的 binding 名。因此 **BehaviorAnimation 放在哪里，决定了它能
驱动哪些控件**——这是它「生效区域」的核心规则。

| 引擎 | 触发处 | source/target 解析范围 | 生效前提 |
|------|--------|------------------------|----------|
| 顶层注册表 | `tick_loading_widgets`（widget_trait.rs） | `get_widget_id_by_binding` + 顶层 `widgets` | source、target、BehaviorAnimation **都是顶层控件** |
| ScrollView 内部 | `tick_animations`（scrollview.rs） | 本容器 `anim_targets`（binding→组件）+ `cached_widget_map` | source、target、BehaviorAnimation **都在同一个 ScrollView 的内容子树里** |

**铁律：驱动件（BehaviorAnimation）、源控件（source）、目标控件（target）三者必须处于同一「引擎」作用域。**

- 三者都在**顶层**（窗口的直接控件树、非任何 ScrollView 内容内）→ 走顶层引擎。
- 三者都在**同一个 `ScrollView` 的内容子树里** → 走该 ScrollView 的内部引擎。
- **跨引擎无效**：顶层的 BehaviorAnimation **驱动不了** ScrollView 内部的 target（反之亦然），
  因为顶层引擎按 `{{字段}}` 绑定名解析、且 ScrollView 内部子件不进顶层 registry，两套引擎互不可见。

### 内部引擎支持跨嵌套 ScrollView「穿透」解析

在内部引擎里，`source` / `target` 按 binding 名（`id`）解析时**会递归穿透内容里的嵌套 `ScrollView`**：
只要驱动件位于某个 `ScrollView` 的内容子树中，它的 source/target 可以是该子树里**任意深度**的控件——
包括**同级组件的子孙**、乃至被**再内层 `ScrollView` 包裹**的子件（`read_source_by_binding` / `apply_target_by_binding`）。

- **解析顺序**：先查本容器 `anim_targets`（含作为叶子登记的嵌套 ScrollView 自身）；未命中则递归进入
  每个嵌套 `ScrollView`，在其自身作用域内继续按名查找。
- **落地方式**：若目标在内层 ScrollView 里，写回/重排都在**内层作用域**完成（内层回写自身模板属性、
  失效自身布局、覆盖自身 `anim_rects`），再由宿主把该内层 ScrollView 标脏 + 整容器重绘，使结果冒泡到绘制。

> 组件示例页（把 `.ui` 片段塞进 `content_slot` 这个 ScrollView）里的 BehaviorAnimation 片段，
> 其源/目标/驱动件全部位于该 ScrollView 内容子树中，因此实际由**内部引擎**驱动；片段内的联动、
> 甚至驱动到片段里**再嵌套的 ScrollView 内部子件**，都能生效。编写时仍需保证三者同在内部引擎（或同在顶层）。

### 目标属性如何「生效」

内部引擎对不同的 `target-property` 采用不同的落地方式（顶层引擎统一走 `set_size`/`set_position`）：

- **`height` / `width`**：把动画后的尺寸**写回内容模板对应属性**，并失效内部布局缓存触发重算
  （`prepare_layout`）→ **同容器下方兄弟节点随之补位**（顶栏折叠时下方列表向上移动，不留空白）。
- **`x` / `y` / `opacity`**：无重排语义，仅通过 `anim_rects` 覆盖目标自身的渲染矩形，
  **只改变目标本身、不引起兄弟重排**。

## 代码演示

### 滚动折叠顶栏

`main_scroll`（ScrollView）的纵向滚动偏移，经区间映射驱动 `header`（顶栏 Label）的高度从
120px 线性折叠到 48px。三者同为根 `VLayout` 的子件（同一作用域），示例页中整体被注入
`content_slot`(ScrollView) 后由内部引擎驱动。

```qml
VLayout {
    width: match_parent
    height: match_parent
    space: 0

    Label {
        id: "header"
        text: "顶栏（随下方滚动折叠）"
        height: 120px
        width: match_parent
        background-color: #409EFF
    }

    ScrollView {
        id: "main_scroll"
        width: match_parent
        height: 0
        weight: 1
        # ... 可滚动的长内容 ...
    }

    # 非可视驱动件：与 header、main_scroll 同处一个容器（同一作用域）
    BehaviorAnimation {
        source: "main_scroll"
        source-property: "scroll-y"
        source-range: "0..200"
        target: "header"
        target-property: "height"
        target-range: "120..48"
        curve: "linear"
    }
}
```

### 用滑块值驱动宽度

`Slider` 的 `value` 驱动某控件的 `width`（源/目标/驱动件仍须同作用域）：

```qml
BehaviorAnimation {
    source: "my_slider"
    source-property: "value"
    source-range: "0..100"
    target: "panel"
    target-property: "width"
    target-range: "120..400"
    curve: "ease-out"
}
```

### 滚动进度指示条（scroll-y → width）

用一条 `Box`/`Label` 的宽度实时反映 `ScrollView` 的滚动进度：源为纵向滚动偏移，目标为进度条宽度。
`main_scroll` 内容总高约 1000px、视口约 400px，可滚动范围约 `0..600`；进度条最大宽 300px。

```qml
VLayout {
    width: match_parent
    height: match_parent
    space: 0

    # 进度条：宽度由滚动偏移驱动
    Label { id: "bar"; width: 0; height: 4px; background-color: #409EFF }

    ScrollView {
        id: "main_scroll"
        width: match_parent
        height: 0
        weight: 1
        # ... 长内容 ...
    }

    BehaviorAnimation {
        source: "main_scroll"
        source-property: "scroll-y"
        source-range: "0..600"
        target: "bar"
        target-property: "width"
        target-range: "0..300"
        curve: "linear"
    }
}
```

### 反向折叠 + 缓动（target-range 反向 + curve）

`target-range` 写成 `"120..48"` 即「源增大→目标减小」的折叠方向；换 `curve: "ease-in-out"`
让折叠在两端更柔和（中段快、首尾慢）。缓动只改变映射曲线的形状，不改变端点值。

```qml
BehaviorAnimation {
    source: "main_scroll"
    source-property: "scroll-y"
    source-range: "0..200"
    target: "header"
    target-property: "height"
    target-range: "120..48"   # 反向：滚动越多，顶栏越矮
    curve: "ease-in-out"
}
```

### 横向滚动联动水平位移（scroll-x → x）

横向滚动的容器驱动某元素做**视差水平位移**。注意：`x` / `y` 目标属性是**绝对坐标语义**
（与 PropertyAnimation 一致），`target-range` 要写元素在容器内的绝对坐标区间，而非相对偏移量。

```qml
BehaviorAnimation {
    source: "h_scroll"
    source-property: "scroll-x"
    source-range: "0..400"
    target: "deco"
    target-property: "x"
    # 绝对坐标：deco 从 x=200 平移到 x=40（反向视差）
    target-range: "200..40"
    curve: "linear"
}
```

### 一个源驱动多个目标（多个 BehaviorAnimation）

同一个 `source` 可以同时挂**多条** BehaviorAnimation，各自驱动不同目标属性（滚动折叠顶栏的
同时，让标题字号缩小）。

```qml
# 联动 1：顶栏高度折叠
BehaviorAnimation {
    source: "main_scroll"
    source-property: "scroll-y"
    source-range: "0..200"
    target: "header"
    target-property: "height"
    target-range: "120..48"
}

# 联动 2：同一源，另一目标属性
BehaviorAnimation {
    source: "main_scroll"
    source-property: "scroll-y"
    source-range: "0..200"
    target: "title"
    target-property: "width"
    target-range: "320..180"
}
```

### 滑块值驱动面板高度（value → height）

`Slider` 的 `value` 作为采集量驱动面板高度（源/目标/驱动件须在同一作用域）：

```qml
HLayout {
    width: match_parent
    height: match_parent
    space: 12px

    Slider { id: "sld"; min: 0; max: 100; value: 30; width: 40px; height: match_parent }

    Label { id: "panel"; text: "高度随滑块变化"; width: 200px; height: 60px; background-color: #f0f9eb }

    BehaviorAnimation {
        source: "sld"
        source-property: "value"
        source-range: "0..100"
        target: "panel"
        target-property: "height"
        target-range: "40..200"
        curve: "ease-out"
    }
}
```

> 以上示例中的 `source` / `target` / `BehaviorAnimation` 均处于同一容器（同一作用域）。
> 若整段被注入 `content_slot`(ScrollView)，则由该 ScrollView 的内部引擎驱动；`height`/`width`
> 目标会引起同容器下方兄弟重排补位，`x`/`y` 目标只改自身渲染矩形。

## BehaviorAnimation Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| source | 驱动源控件的 `id`（binding 名） | string | — | 无 |
| source-property | 从源控件采集的量 | string | scroll-y / scroll-x / value / x / y | scroll-y |
| source-range | 映射输入区间 | string | `"a..b"` 或 `"a,b"` | 0..1 |
| target | 被驱动控件的 `id`（binding 名） | string | — | 无 |
| target-property | 写入目标的属性 | string | x / y / width / height / opacity | height |
| target-range | 映射输出区间（可反向，如 `120..48`） | string | `"a..b"` 或 `"a,b"` | 0..1 |
| curve | 缓动曲线 | string | linear / ease-in / ease-out / ease-in-out / out-bounce / in-out-cubic | linear |

### source-property 采集量含义

| 取值 | 采集内容 | 常见源控件 |
|------|----------|-----------|
| scroll-y | 纵向滚动偏移（`scroll_offset`） | ScrollView |
| scroll-x | 横向滚动偏移（`scroll_offset_x`） | ScrollView |
| value | 控件当前值 | Slider / Progress |
| x / y | 控件自身位置 | 任意（回退几何位置） |

> 采集量与源控件类型不匹配时有回退：如 `scroll-y` 作用于非 ScrollView 会退回读取其 `y` 位置。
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

## 注意事项

::: warning 注意
- **作用域必须一致**：`source`、`target` 与 BehaviorAnimation 三者要么都在顶层，要么都在**同一个**
  ScrollView 的内容子树内；跨作用域会静默不生效（引擎按 binding 名在自身作用域解析，找不到即忽略）。
- **`source` / `target` 用 `id` 字符串引用**，不是 widget_id；对应控件必须显式写 `id: "xxx"`。
- **`source-range` / `target-range` 是字符串**（`"0..200"` 或 `"0,200"`），不是数字字面量；
  解析失败（如写成 `"abc"`）会保留默认区间 `0..1`。
- `target-property` 为 `height`/`width` 时在 ScrollView 内部会触发**兄弟重排补位**；`x`/`y`/`opacity`
  只改目标自身矩形、不重排。
- `opacity` 作为目标属性**已实装**：区间映射出的值写进渲染层的透明度作用域（`ALPHA_OWN`
  唯一真源），目标件连同其子树一同变淡；换算尺与 DSL 静态声明、PropertyAnimation 完全一致。
  详见 [Container 通用属性 opacity](container.md)。
- 每帧轮询、仅变化才重绘：源值不变时不会产生额外重绘开销。
- 非可视组件，放在布局中的哪个位置都不影响外观，但**影响它所在的作用域**（顶层 / 哪个 ScrollView），
  进而决定可驱动的控件集合。
:::

## 相关组件

- [状态机与隐式动画 visualState](visual_state.md)（**三别**：BehaviorAnimation = 每帧轮询、**源件**采集量实时驱动**目标件**（跨件）；visual_state = 宿主按**命名状态跃变**切换自身属性 + 隐式动画自动过渡）
- [PropertyAnimation 属性动画](property_animation.md)
- [FrameAnimation 帧动画](frame_animation.md)
- [ScrollView 滚动视图](scrollview.md)
