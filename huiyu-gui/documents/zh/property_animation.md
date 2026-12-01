# PropertyAnimation 属性动画

## 概述

属性动画（PropertyAnimation）对目标控件的指定属性在 `from` 与 `to` 之间做平滑插值过渡，可配置持续时间、缓动曲线、循环、反向等。它是**非可视组件**，由渲染管线帧同步驱动，通过 `target` 指向要动画的控件。可在 `.ui` 文件中以 `PropertyAnimation` 声明。

`property` 接受**任意数值属性名**：具名属性走各自的专用通路（见下表），其余属性名经 `Widget::set_attr` 通用数值通路写回目标控件——控件认识什么属性，动画就能动什么属性。

### property 属性一览

| property 值 | 通路 | 说明 |
|---|---|---|
| `x` / `y` / `width` / `height` | 几何（anim_rects 覆盖矩形） | 绝对坐标/尺寸语义，见下方注意事项 |
| `opacity`（别名 `alpha`） | 渲染层透明度表（`ALPHA_OWN`） | 作用于目标件及其子树，非控件字段 |
| `position-x/y/z`、`scale`、`rotate` | Scene3D 实体字段 | 需配合 `entity:` 指向实体名 |
| `path-x` / `path-y` / `path-rotation` | PathAnimation 内部槽位 | 一般不由 DSL 直接使用 |
| **其余任意属性名** | `Widget::set_attr(name, 当前帧值)` | 目标控件不认识的属性自然 no-op |

**任意数值属性的典型用点**——平滑滚动（`ScrollView` 已暴露 `scroll-offset` / `scroll-offset-y` / `scroll-offset-x` 属性，走与用户滚动同一把尺：钳制、物理像素吸附、@scroll 冒泡）：

```qml
ScrollView {
    id: "detail_pane"
    width: 400px
    height: 300px
}
PropertyAnimation {
    target: "detail_pane"
    property: "scroll-offset"
    from: 0
    to: 1200
    duration: 600
    easing: "ease-out"
    auto-start: true
    @finished: "on_scroll_done"
}
```

> ⚠ 动画期间偏移逐帧变化会逐帧冒泡 `@scroll` 事件；若 `.ui` 的 `@scroll` 回调会反向修改偏移，请避免与动画互相打架。

## 代码演示

### 平移动画

对 id 为 `myButton` 的控件，将其 `x` 从 0 动画到 200，耗时 500ms，缓入缓出。

```qml
PropertyAnimation {
    target: "myButton"
    property: "x"
    from: 0
    to: 200
    duration: 500
    easing: "ease-in-out"
    auto-start: true
    @finished: "on_anim_finished"
}
```

```rust
#[callback]
async fn on_anim_finished(&mut self) {
    // 动画完成后回调
}
```

### 尺寸 + 循环

```qml
PropertyAnimation {
    target: "box"
    property: "width"
    from: 100
    to: 300
    duration: 800
    easing: "out-bounce"
    loop: true
    auto-start: true
}
```

### 滚动字幕（Marquee）

把一个带背景的 `Label`（固定宽度）的 `x` 从视口右外动画到左外，配合 `loop: true` + `linear` 缓动即得循环滚动的字幕条。
当目标处于 `ScrollView`（如示例的 `content_slot`）内部时，属性动画的绝对 `x` 会被**裁剪到视口矩形**
（`[self.x, self.x + inner_width]`），两端溢出的文字自动不可见，且不会污染相邻区域。

```qml
Label {
    id: "marquee_text"
    text: "欢迎使用 huiyu-gui 属性动画滚动字幕，由 PropertyAnimation 驱动，从右侧进入向左循环滚动，溢出部分自动裁剪。"
    font-size: 18px
    color: #ffd54d
    background-color: #1f2329
    width: 900px
    height: 40px
    v-align: center
}
PropertyAnimation {
    target: "marquee_text"
    property: "x"
    # x 为绝对坐标语义：起点取视口右缘外（隐藏进入），终点取 左缘 - 文本宽（完全移出左边）
    from: 1060
    to: -680
    duration: 10000
    easing: "linear"
    loop: true
    auto-start: true
}
```

> `from`/`to` 为绝对坐标，需根据目标所在容器（如 `content_slot` 视口 `x[221,1050]`）选取，
> 使文字能完整从右侧进入、并从左侧完全退出（避免循环回到起点时文字残影）。
> DSL 数字字面量支持可选前导负号（如 `to: -680`），因此终点可取到负值以让文字完全移出视口左侧。

## PropertyAnimation Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| target | 目标控件的 ui_name（id） | string | — | 无 |
| property | 要动画化的属性：具名属性走专用通路，**其余任意数值属性名**经 `set_attr` 通用通路写回 | string | x / y / width / height / opacity / Scene3D 实体属性 / 任意数值属性名（如 `scroll-offset`、`scroll-offset-x`） | x |
| from | 起始值 | number | — | 0 |
| to | 结束值 | number | — | 100 |
| duration | 持续时间（毫秒） | number | — | 300 |
| easing | 缓动曲线 | string | linear / ease-in / ease-out / ease-in-out / out-bounce / in-out-cubic | linear |
| loop | 是否循环播放 | boolean | true / false | false |
| reverse | 是否反向（to → from） | boolean | true / false | false |
| auto-start | 创建后是否自动开始 | boolean | true / false | false |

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

## PropertyAnimation Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @finished | 动画完成（未循环且到达结束值）时触发 | — |

## PropertyAnimation API

| 方法 | 说明 | 返回 |
|------|------|------|
| `start()` | 开始播放（重置进度） | — |
| `pause()` / `resume()` | 暂停 / 恢复 | — |
| `stop()` | 停止并回到起始值 | — |
| `tick(now_ms)` | 帧同步驱动，插值并返回属性是否变化 | `bool` |
| `apply_to_widget(widget)` | 将当前插值应用到目标控件 | — |
| `is_running()` / `is_finished()` | 播放中 / 已完成 | `bool` |

::: warning 注意
- `property` 的 `opacity`（`alpha`）**已实装**：插值结果写进渲染层的透明度作用域（`ALPHA_OWN`
  唯一真源），**不是**控件字段 ⇒ 目标件与它的整棵子树一同变淡。取值支持 `0..1` 分数、`0..255` 字节
  与 `%` 三种形态，换算尺与 DSL 静态声明完全相同。详见 [Container 通用属性 opacity](container.md)。
- `duration` 为 0 时立即到达结束值。
- `reverse` 为真时以 `to → from` 方向插值。
- 缓动值别名：`width`/`w`、`height`/`h`、`opacity`/`alpha`；`ease-in-out`/`easeinout` 等两种写法均可。
- 循环播放到达终点会重置计时继续，因此循环动画**不会**触发 `@finished`。
- **任意数值属性**（非具名 `property`）：每帧经目标控件的 `set_attr` 写回当前插值，与 BehaviorAnimation 的 Custom 通路同款；属性名归一为小写。拼写错误不再导致整条动画声明被静默丢弃，而是落一个控件不认识的属性、动画空转——DSL 写错时请以日志为准排查。
- `x`/`y` 为**绝对坐标语义**（非相对偏移）；若目标在 `ScrollView` 内，动画矩形会被横向裁剪到视口 `[self.x, self.x + inner_width]`，移出部分不绘制（适用于滚动字幕）。若目标在顶层且移出容器，可能在相邻组件上残留拖影，位移区间应尽量落在容器内。
:::

## 相关组件

- [状态机与隐式动画 visualState](visual_state.md)（**三别**：PropertyAnimation = 时间驱动的一次性补间、按 `target` 指向它件；visual_state = 宿主按**命名状态自我切换 + 自我过渡**，无需独立驱动件）
- [FrameAnimation 帧动画](frame_animation.md)
- [SpriteAnimation 精灵动画](sprite_animation.md)
