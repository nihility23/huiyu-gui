# Slider 滑块

## 概述

滑块（Slider）通过拖动改变数值，适合表示连续性或区间性的设置，如音量、进度、主题切换等。

## 代码演示

### 基础用法

```qml
Slider {
    width: 200px
    height: 40px
    min: 0
    max: 100
    value: 50
    step: 1
    show-value: true
    @change: "on_slider_change"
}
```

```rust
#[callback]
async fn on_slider_change(&mut self, event: &Event) {
    let value = event.value.as_ref().and_then(|v| v.as_f32()).unwrap_or(0.0);
    info!("[zoo] Slider value = {}", value);
}
```

### 垂直方向

设置 `orientation: vertical`（也接受简写 `v`）后，滑轨在控件内**水平居中**，已填充段从**底部**向上生长，数值越大手柄越高；`@input` / `@change` 与水平方向完全一致。

```qml
Slider {
    width: 40px
    height: 200px
    orientation: vertical
    min: 0
    max: 100
    value: 30
}
```

垂直滑块通常并排摆放成一组（音量 / 均衡器等），轨道厚度、手柄尺寸、配色均可逐个调整：

```qml
HLayout {
    width: match_parent
    height: 176px
    space: 56px
    v-align: center
    Slider { width: 32px height: 140px orientation: vertical min: 0 max: 100 value: 30 step: 5 show-value: true @input: "on_slider_input" @change: "on_slider_change" }
    Slider { width: 32px height: 140px orientation: vertical min: 0 max: 100 value: 60 fill-color: #67c23a handle-color: #ffffff @change: "on_slider_change" }
    Slider { width: 32px height: 140px orientation: vertical min: 0 max: 200 value: 120 step: 10 track-thickness: 6px track-color: #3a3a40 fill-color: #e6a23c show-value: true @change: "on_slider_change" }
    Slider { width: 36px height: 140px orientation: vertical min: 0 max: 100 value: 80 handle-width: 24px handle-height: 14px handle-color: #f56c6c show-value: true @change: "on_slider_change" }
}
```

::: tip 垂直方向的尺寸约定
- 手柄默认尺寸为 `handle-width = max(width × 0.5, 8px)`、`handle-height = 10px`；水平方向则相反（宽 10px、高取 `height × 0.5`，最小 8px）。
- `width` 只决定手柄宽度与轨道居中位置；绘制时另有一个铺底清残影的色盒向左、右各溢出 `手柄宽/2 + 2px`，视觉宽度会略大于 `width`。
- `show-value` 的数值文本画在控件**右侧**（`x + width + 6`，盒宽 30px），因此并排时相邻间距建议 ≥ `手柄宽/2 + 38px`，避免文本压到下一个滑块（上例手柄宽 16 / 24，间距 56px）。
:::

### 自定义手柄图标与配色

`icon` / `hover-icon` / `active-icon` 分别对应手柄的正常 / 悬停 / 拖拽三种状态的图片；结合 `{{字段}}` 绑定与 `set_widget_attr`，可实现"滑动切换主题"的动态效果。

```qml
Slider {
    min: 0
    max: 100
    value: 70
    show-value: true
    icon: {{slider_icon}}
    track-color: {{slider_track_color}}
    fill-color: {{slider_fill_color}}
    handle-color: {{slider_handle_color}}
    handle-width: 24
    handle-height: 24
    track-thickness: 5
    @change: "on_dynamic_slider_change"
}
```

```rust
#[callback]
async fn on_dynamic_slider_change(&mut self, event: &Event) {
    let widget_id = event.widget_id;
    let value = event.value.as_ref().and_then(|v| v.as_f32()).unwrap_or(0.0);
    // 按数值区间切换图标与配色
    let (icon, fill) = if value < 30.0 { ("assets/image/a.jpg", "#e05c5c") } else { ("assets/image/b.png", "#4caf7d") };
    let registry = view_registry.lock().await;
    let reg = registry.get_by_ui_name("zoo.ui").unwrap().get_widget_registry();
    reg.lock().unwrap().set_widget_attr(widget_id, "icon", icon);
    reg.lock().unwrap().set_widget_attr(widget_id, "fill-color", fill);
}
```

## Slider Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| min / max | 取值范围 | number | — | 0 / 100 |
| value | 当前值 | number | — | — |
| step | 拖动步长 | number | — | — |
| orientation | 排列方向 | string | horizontal / vertical | horizontal |
| show-value | 是否显示当前数值 | boolean | true / false | false |
| icon | 手柄图标（正常态，图片路径） | string | — | — |
| hover-icon | 手柄图标（悬停态） | string | — | — |
| active-icon | 手柄图标（拖拽态） | string | — | — |
| track-color | 滑轨底色 | string | 颜色值 | 主题色 |
| fill-color | 已填充段颜色 | string | 颜色值 | 主题色 |
| handle-color | 手柄颜色 | string | 颜色值 | 主题色 |
| track-thickness | 滑轨厚度 | number (px) | — | — |
| handle-width / handle-height | 手柄尺寸 | number (px) | — | — |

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

## Slider Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @input | **拖动滑块过程中**，值每次发生变化时实时触发 | `event.value.as_f64()` 取当前值；`event.widget_id` |
| @change | **点击/按下**滑轨或手柄（`handle_mouse_click`）时触发，`value` 为按下后定位的新值 | `event.value.as_f64()` 取当前值；`event.widget_id` |

```qml
Slider {
    min: 0
    max: 100
    value: {{volume}}
    @input:  "on_volume_input"
    @change: "on_volume_change"
}
```

::: tip @input 与 @change
- `@input` 在拖动过程中随值变化**实时、多次**触发（仅当值确实改变时派发，避免抖动）。
- `@change` 在鼠标**按下定位**的那一刻触发一次。
- 拖动**松开**时不额外派发 `@change`（与 Element 的"松手提交"略有差异）。
:::

## 运行时方法（命令式）

| 方法 | 说明 |
|------|------|
| `set_value(f32)` / `set_range(min, max)` / `set_step(f32)` | 运行期设值 / 范围 / 步长 |
| `set_orientation(dir)` | 水平 / 垂直方向 |
| `set_icon` / `set_hover_icon` / `set_active_icon` | 设三态手柄图标 |
| `set_widget_attr(id, "icon"/"fill-color"/.., ..)` | 动态改图标与配色（如主题联动） |

## 相关组件

- [Progress 进度条](progress.md)
- [Switch 开关](switch.md)
