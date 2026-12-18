# SpriteAnimation 精灵动画

## 概述

精灵动画（SpriteAnimation）用于播放逐帧动画，支持两种模式：**精灵图模式**（一张大图按 `columns × rows` 网格切割为多帧）和**逐帧图片序列模式**（逗号分隔的多张图片路径）。可配置帧率、循环、自动播放与水平/垂直翻转。可在 `.ui` 文件中以 `SpriteAnimation` 声明。

## 代码演示

### 精灵图模式

一张 `hero.png` 按 4 列 3 行切割，共 12 帧，以 24 FPS 循环播放。

```qml
SpriteAnimation {
    src: "assets/hero.png"
    columns: 4
    rows: 3
    total-frames: 12
    fps: 24
    loop: true
    auto-play: true
}
```

### 逐帧图片序列

```qml
SpriteAnimation {
    frame-paths: "f0.png,f1.png,f2.png,f3.png"
    fps: 12
    flip-horizontal: true
}
```

## SpriteAnimation Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 精灵图路径（网格切割模式） | string | 图片路径 | 无 |
| columns / cols | 精灵图水平帧数 | number | — | 1 |
| rows | 精灵图垂直帧数 | number | — | 1 |
| total-frames / frames | 总帧数（默认 `columns × rows`） | number | — | columns*rows |
| frame-paths | 逐帧图片路径列表（逗号分隔） | string | — | 空 |
| fps | 帧率 | number | — | 12 |
| loop | 是否循环播放 | boolean | true / false | true |
| auto-play | 创建后是否自动播放 | boolean | true / false | true |
| flip-horizontal | 是否水平翻转 | boolean | true / false | false |
| flip-vertical | 是否垂直翻转 | boolean | true / false | false |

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

## SpriteAnimation API

| 方法 | 说明 | 返回 |
|------|------|------|
| `set_sprite_sheet(path, cols, rows, total)` | 设置精灵图模式 | — |
| `add_frame_path(path)` | 追加一帧图片（序列模式） | — |
| `set_fps(fps)` | 设置帧率（同步计算帧间隔） | — |
| `play()` / `pause()` / `resume()` / `stop()` | 播放 / 暂停 / 恢复 / 停止（回第一帧） | — |
| `goto_frame(frame)` | 跳转到指定帧 | — |
| `tick(now_ms)` | 由定时器驱动推进帧，返回帧是否变化 | `bool` |
| `is_playing()` | 是否正在播放 | `bool` |

## SpriteAnimationState

`Stopped`（停止，回到第一帧）/ `Playing`（播放中）/ `Paused`（暂停）。

::: warning 注意
- **渲染取帧优先级**：`frame-paths` 非空时取 `frame-paths[current-frame]`（越界回落 `sprite-sheet`）；否则按 `frame-columns × frame-rows` 从 `sprite-sheet` 切格取当前帧；两者都无或解码失败时退化为占位色块并输出一次降级诊断（不再显示 `F{帧号}` 调试文本）。解码与 `Image` 共用同一缓存与热替换口径。
- `flip-horizontal` / `flip-vertical` 对**实际输出**生效（裁剪后的子图按控件中心镜像），不再只影响状态。
- 序列模式下 `add_frame_path` 会以列表长度覆盖 `total_frames`；切格时 `total_frames` 会被 clamp 到 `columns × rows`。
- 非循环播放到达末帧后自动进入 `Stopped`。
:::

## 相关组件

- [FrameAnimation 帧动画](frame_animation.md)
- [PropertyAnimation 属性动画](property_animation.md)
- [Image 图片](image.md)
