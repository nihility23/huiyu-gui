# PathAnimation 路径动画

## 概述

路径动画（PathAnimation）沿**声明式路径**（SVG path 或预设形状）驱动目标控件平滑运动：按弧长参数化推进、可配缓动曲线。与 [PropertyAnimation](property_animation.md) 一样是**非可视组件**（不绘制自身），由渲染管线帧同步驱动（`tick_loading_widgets` 每帧调用）。

`target` 指向目标控件的 DSL 字符串 `id`，每帧把路径采样点写为目标控件的绝对坐标。

## 代码演示

```qml
BoxLayout {
    id: "track_area"
    width: match_parent
    height: 320px
    background-color: #f5f7fa

    Button { id: "ball" text: "●" width: 28px height: 28px background-color: #409EFF border-radius: 14px }

    # 小球沿 S 形贝塞尔路径往复运动
    PathAnimation {
        target: "ball"
        path: "M 300,120 C 420,40 620,200 780,120 L 780,300 C 620,380 420,220 300,300"
        duration: 6000
        easing: "ease-in-out"
        repeat: true
        auto-start: true
    }
    # 预设圆弧路径：菱形沿整圆轨道
    PathAnimation {
        target: "ball2"
        path-preset: "arc(540,220,140,0,360)"
        duration: 5000
        easing: "linear"
        rotate-along: true
        repeat: true
    }
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/path_animation.ui`（启动中心「路径动画 PathAnimation」分类页，两条路径两种目标）。

## PathAnimation Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| target | 目标控件的 DSL `id` | string | — | — |
| path | SVG path 字符串（`M/L/C/Q/A/Z` 等命令），坐标为**绝对坐标**语义，需落在可视区内 | string | — | — |
| path-preset | 预设形状（`path` 存在时忽略本属性） | string | `line(x1,y1,x2,y2)` / `arc(cx,cy,r,startDeg,endDeg)` / `ellipse(cx,cy,rx,ry,startDeg,endDeg)` | — |
| duration | 单次运动时长 | number (ms) | — | 3000 |
| easing | 缓动曲线 | string | `linear` / `ease-in` / `ease-out` / `ease-in-out` / `out-bounce` / `in-out-cubic` | linear |
| rotate-along | 朝向是否跟随切线 | boolean | true / false | false |
| repeat | 是否循环播放 | boolean | true / false | false |
| auto-start | 创建后是否自动开始 | boolean | true / false | true |

`path` 与 `path-preset` 均缺失（或预设串非法）时回退为水平线段 `M 0,0 L 100,0`。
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

## PathAnimation Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @finished | 非循环模式播放到终点（状态转为 Finished）时 | — |

## 运行时方法（PathAnimation 实例）

`start()` / `stop()`（回到起点）/ `pause()` / `resume()` / `is_running()` / `is_finished()`；循环模式到达终点时自动从头重播，不派发 @finished。

::: warning 注意
- `path` 坐标是绝对坐标语义：示例嵌于右侧内容槽时，坐标需落在 content_slot 可视区内，否则目标会运动到不可见位置。
- `rotate-along` 已解析并逐帧产出切线角度（经 `PathRotation` 属性写向目标的 `set_rotation`），但当前各 Widget 的 `set_rotation` 均为默认空实现，**目标暂不会真实旋转**，仅位置生效。
- `target` 未命中任何控件 id 时本组件静默无效。
:::

## 相关组件

- [PropertyAnimation 属性动画](property_animation.md)
- [BehaviorAnimation 行为联动动画](behavior_animation.md)
- [PathLayout 路径布局](path_layout.md)
- [SpriteAnimation 精灵动画](sprite_animation.md)
