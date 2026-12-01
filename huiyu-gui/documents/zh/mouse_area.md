# MouseArea 鼠标交互覆盖层

## 概述

`MouseArea` 仿 QML `MouseArea`：一个**本身不可见**（可选调试底色 / 边框）的矩形区域，专门**捕获并转发鼠标交互信号**，不承担绘制职责。典型用法是叠加在 `Canvas` / 内容之上（放进 `BoxLayout`——堆叠布局，两子件均 `match_parent` 即叠于同一矩形，`MouseArea` 声明在后 z 序更高、透明但拦截鼠标），由应用层 `#[callback]` 据信号维护交互状态。

与 `Canvas` 复用同一套「区域 → 局部坐标」鼠标派发机制：`@mousedown`/`@mousedrag`/`@mouseup`/`@mousemove` 的 `value` 统一为**区域左上角局部坐标** `"x,y"`（`@wheel` 额外携带增量 `"x,y,delta"`，delta 正=向上；`@click` 在抬起仍位于区域内时补发；`@doubleclick` 命中区域即触发）。`MouseArea` 结构体近似无状态，仅记录按下态与 `containsMouse` 供事件序列判定。

## 代码演示

`BoxLayout` 为堆叠布局：`Canvas` 打底绘制，`MouseArea` 透明覆盖其上捕获全部鼠标事件。

```qml
BoxLayout {
    width: match_parent
    height: 0
    weight: 1

    Canvas { id: "ma_canvas" width: match_parent height: match_parent background-color: #eef3fb }

    MouseArea {
        id: "ma_overlay"
        width: match_parent
        height: match_parent
        hover-enabled: "true"       # 开启 @mouseenter/@mouseleave/@mousemove
        accepted-buttons: "left"    # left / right / all（决定按下/点击/拖拽/抬起信号）
        event-throttle: "16"        # @mousedrag/@mousemove 前缘节流（毫秒，0=不节流）
        @mousedown:   "on_area_down"
        @mousedrag:   "on_area_drag"
        @mouseup:     "on_area_up"
        @click:       "on_area_click"
        @doubleclick: "on_area_double"   # 别名 @dblclick
        @wheel:       "on_area_wheel"
        @mouseenter:  "on_area_enter"    # 别名 @entered
        @mouseleave:  "on_area_leave"    # 别名 @exited
        @mousemove:   "on_area_move"
    }
}
```

回调中解析局部坐标的范式：

```rust
// 从 "x,y" 局部坐标字符串解析
fn parse_xy(event: &Event) -> Option<(f32, f32)> {
    let s = event.value.as_ref().and_then(|v| v.as_str())?;
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

// @mousedrag：拖拽态下把绘制目标跟随到当前光标局部坐标，重绘 Canvas
#[callback]
async fn on_area_drag(&mut self, event: &Event) {
    if self.dragging.get() {
        if let Some((lx, ly)) = parse_xy(event) {
            let (gx, gy) = self.grab.get();
            self.ball.set(Some((lx - gx, ly - gy)));
            self.status_label = format!("拖拽中 @ ({:.0}, {:.0})", lx, ly);
            self.repaint();   // global_api::update_all_canvases 命中 ma_canvas 重排图元（回调后自动整帧重绘）
        }
    }
}
```

交互态（小球位置 / 半径 / 是否拖拽 / 抓取偏移）直接放视图字段，用 `#[state]` 标记：
坐标元组这类既无 DSL 文本可对偶、也不满足 `FromStr + Display` 的类型，标了 `#[state]`
就会被 `#[view]` 宏的全部绑定臂跳过，于是状态跟着页面实例走（重复进入即复位），
不再需要无键 `thread_local`（见 `view/mouse_area_demo.rs`）。用 `Cell` 承载是因为
`repaint` 的绘制闭包交给全局画布遍历、闭包内不能再借用 `self`。

## MouseArea Attributes

| 参数 | 说明 | 默认值 |
|------|------|--------|
| `x` / `y` / `width` / `height` | 区域矩形（局部坐标基准；命中判定 `is_inside` 以此为准） | 布局给定 |
| `enabled` | 为 `false` 时不派发任何按下/拖拽/抬起/点击/双击/滚轮/悬停信号（QML `enabled`） | `true` |
| `hover-enabled` | 是否开启悬停信号 `@mousemove`/`@mouseenter`/`@mouseleave`（QML `hoverEnabled`） | `false` |
| `accepted-buttons` | 接受的鼠标按键 `"left"` / `"right"` / `"all"`（仅决定按下/点击/拖拽/抬起；右键恒经 `@contextmenu` 全局派发） | `"left"` |
| `event-throttle` | 高频 `@mousedrag`/`@mousemove` 前缘节流间隔（毫秒，`0`=不节流） | `0` |
| `background-color` / `border-*` | 可选调试底色/边框，用于可视化命中区域；默认完全不可见 | 空（透明） |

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

## MouseArea Events

事件与 QML 信号对齐：

| 事件 | QML 信号 | `event.value` |
|------|----------|---------------|
| `@mousedown` | pressed | `"x,y"` 局部坐标 |
| `@mousedrag` | positionChanged·拖拽 | `"x,y"` 局部坐标（受 `event-throttle` 节流） |
| `@mouseup` | released | `"x,y"` 局部坐标 |
| `@click` | clicked | 抬起仍位于区域内时补发 |
| `@doubleclick` / `@dblclick` | doubleClicked | `"x,y"` 命中区域即触发 |
| `@wheel` | wheel | `"x,y,delta"`（delta 正=向上） |
| `@mouseenter` / `@entered` | entered | `"x,y"`（需 `hover-enabled`） |
| `@mouseleave` / `@exited` | exited | `"x,y"`（需 `hover-enabled`） |
| `@mousemove` | positionChanged·悬停 | `"x,y"`（需 `hover-enabled`） |
| `@contextmenu` | 右键 | 恒经全局右键派发 |

- `containsMouse`（QML 同名）：进入 / 离开时分别触发 `@mouseenter`/`@mouseleave`，应用侧可据此维护高亮态。

## 可运行示例

启动中心「MouseArea 鼠标交互」卡片（`huiyu-gui-example/assets/ui/ac/mouse_area.ui` + `huiyu-gui-example/src/view/mouse_area_demo.rs`）演示了**覆盖层拖拽**（把小球拖到光标处）、滚轮缩放半径、双击复位居中、悬停进入/离开高亮描边与实时光标坐标回报。

> 与 `Canvas` 鼠标交互的区别：`Canvas` 既绘制又接收鼠标；`MouseArea` **只接收鼠标、不绘制**，适合把「交互层」与「可视内容」解耦（如覆盖在任意组件树 / 图片 / 表格上方做框选、拖放、手势热区）。改 `.ui` 资源后需 `cargo clean -p huiyu-gui-example` 强制重烤。

## 相关组件

- [Canvas 画布](canvas.md)
- [Surface 曲面](surface.md)
- [Image 图片](image.md)
