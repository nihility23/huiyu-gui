# Tooltip 文字提示

## 概述

文字提示（Tooltip）在目标区域旁弹出简短说明文本，带指向箭头，通过 **Overlay 层**渲染并可覆盖兄弟组件。支持 12 个方向定位、显示延迟、淡入动画和窗口边界自动修正。气泡的**底色 / 边框 / 文字 / 箭头颜色、圆角、线宽、内边距、字体族与字重**均可由 DSL 配置，超出 `max-width` 的文本自动折行。可在 `.ui` 文件中通过 `Tooltip` 标签声明。

## 代码演示

### 基础用法

```qml
Tooltip {
    text: "这是一个按钮的提示"
    direction: top
    delay: 500
}
```

### 指定方向与间距

```qml
Tooltip {
    text: "右下角提示"
    direction: bottom-right
    gap: 10
    font-size: 13
    max-width: 200
}
```

### 自定义气泡样式

气泡的底色/边框/文字/箭头颜色、圆角、字重均可配置；`arrow-color` 不写则跟随 `bg-color`。

```qml
Tooltip {
    text: "白底灰边、箭头与边框同色"
    direction: left
    bg-color: #ffffff
    border-color: #909399
    text-color: #303133
    arrow-color: #909399
    arrow-size: 10px
    border-radius: 10px
    font-weight: bold
}
```

```qml
# 方角粗边框，或直接关掉指向箭头（关闭后气泡会自动贴回 gap 处）
Tooltip { text: "方角粗边" direction: bottom bg-color: #1f2329 border-color: #409eff border-radius: 0 border-width: 2px }
Tooltip { text: "无箭头" direction: right show-arrow: false }
```

### 长文本自动折行

超出 `max-width` 的文本会逐字折行并逐行绘制；行高为 `font-size + 2`。

> 硬换行看的是**真实换行符**：`.ui` 词法不对字符串做转义解析，写 `\n` 会原样显示两个字符；
> 需要换行请由 Rust 侧 `text` 赋值、`{{}}` 绑定值携带 `\n`，或直接依赖 `max-width` 自动折行。

```qml
Tooltip {
    text: "这是一段很长的提示文本，超过 max-width 后会自动折行显示，不再被截断为首行。"
    max-width: 160px
    padding-h: 14px
    padding-v: 8px
}
```

## Tooltip Attributes

### 行为与定位

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| text | 提示文本 | string | — | `""` |
| direction | 相对目标的弹出方向 | string | top / top-left(tl) / top-right(tr) / bottom(b) / bottom-left(bl) / bottom-right(br) / left(l) / left-top(lt) / left-bottom(lb) / right(r) / right-top(rt) / right-bottom(rb) | top |
| delay | 显示延迟（毫秒） | number | — | 500 |
| gap | 提示框与目标的间距（px）；箭头顶端停在距目标 `gap` 处 | number | — | 8 |

### 气泡样式

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| bg-color | 气泡背景色 | string | 颜色值 | rgb 55,55,65 |
| border-color | 气泡边框色 | string | 颜色值 | rgb 90,90,105 |
| border-width | 边框线宽（0 = 不描边） | number (px) | — | 1 |
| border-radius | 气泡圆角半径 | number (px) | — | 6 |
| text-color | 提示文字颜色 | string | 颜色值 | rgb 230,230,240 |
| arrow-color | 箭头填充色，**不写则跟随 `bg-color`** | string | 颜色值 | 跟随底色 |
| arrow-size | 箭头顶点伸出气泡边缘的长度（同时是底边的一半） | number (px) | — | 6 |
| show-arrow | 是否绘制指向箭头；`false` 时定位也不再为箭头预留空间 | bool | true / false | true |
| padding-h / padding-v | 气泡内边距（水平 / 垂直） | number (px) | — | 10 / 6 |

### 文本样式

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| font-size | 文字字号 | number (px) | — | 12 |
| font-family | 文字字体族 | string | — | `"Microsoft YaHei"` |
| font-weight | 文字字重 | string | normal / bold / medium / light / thin（数字写法 `600`~`900` 等同 bold，其余回落 normal） | normal |
| max-width | 文本最大宽度（超出自动逐字折行） | number (px) | — | 300 |

### 目标锚点框（可选可见）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|------|--------|
| background-color | **悬停锚点框**背景色（非气泡底色）；设置后把自身 x/y/width/height 画出来，否则锚点不可见 | string | 颜色值 | — |
| target-text | 锚点框内显示文本（提示用户在哪里悬停） | string | — | — |
| target-text-color | 锚点框文字颜色 | string | 颜色值 | rgb 255,255,255 |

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

## Tooltip API

| 方法 | 说明 | 返回 |
|------|------|------|
| `show_at(x, y, w, h, text)` | 在指定目标区域旁显示提示（触发淡入） | — |
| `hide()` | 隐藏并重置淡入状态 | — |
| `update()` | 推进淡入动画（每帧调用） | — |
| `get_opacity()` | 当前淡入透明度（0~1） | `f32` |
| `plan()` | 产出本次弹出的「几何 + 样式 + 已折好的文本行」快照，`Widget::render` 与 Overlay 共用同一份 | `BubblePlan` |
| `create_overlay_entry(source_id)` | 生成 Overlay 渲染条目（刷新区域取 `plan.overlay_bounds()` = 气泡 ∪ 箭头） | `OverlayEntry` |
| `registry.show_tooltip(widget_id)` | 由回调按 ID 触发显示 | — |

`BubblePlan` 的公开字段（`x/y/w/h`、`lines`、`arrow`、`radius`、`font_weight` …）可用于自定义绘制或测试断言；
`parse_font_weight(s)`（模块级公开函数）对 `bold` / `thin` / `light` / `medium` 的取值与 CheckBox 的 `resolved_weight` 一致，
并额外接受数字写法 `600`~`900`（归为 Bold）；其余无法识别的写法回落 Normal。

::: warning 注意
- Tooltip 的 `x/y/width/height` 表示**目标区域**（锚点），提示框实际位置依 `direction` 环绕该区域计算。
- 淡入按帧递增 `0.1`，约 10 帧到全不透明；隐藏后立即复位。
- 超出窗口边界时会自动向内修正位置。
- **箭头**：底边贴在气泡填充区边界（内缩一个 `border-width` 以盖住该段边框），顶点朝目标伸出 `arrow-size`，
  两条斜边按 `border-color` 描出，与气泡边框连成一体。正方向（top/bottom/left/right）箭头对准目标中心，
  角落变体对准目标边缘内侧 16px，并会被夹到圆角之外（不会咬掉圆角）。
- 文本宽度按字符估算（CJK≈1em、ASCII≈0.58em），超出 `max-width` 时**逐字折行并逐行绘制**；
  含**真实换行符**的文本先按换行分段（`.ui` 字面量不解析 `\n` 转义）。行高为 `font-size + 2`，整块文本在气泡内水平/垂直居中。
- 气泡边框采用「外层铺边框色 + 内层铺底色」而非 stroke，避免整数截断产生的毛边；`border-width: 0` 时只铺底色。
- Tooltip 的 Overlay `click_fn` 恒返回 `false`，即不拦截鼠标点击；Overlay 层对悬停与点击均穿透，不影响下方组件交互。
- 在 ScrollView 内声明时，悬停目标区即注册气泡 Overlay（**不受视口裁剪**，可浮出容器边缘）；离开目标区/移出容器时自动注销，内容滚动时也会强制注销。
:::

::: tip 数据绑定
静态属性由 `create_widget` 工厂臂读取，而 `{{}}` 绑定与设计器的实时改属性走 `Widget::set_attr`；
上表全部属性名（含 `bg-color` / `font-weight` / `show-arrow`）在两条路径上的语义一致。
绑定路径下 `arrow-color` 传空串表示**恢复跟随气泡底色**。

> Tooltip 早期未覆写 `set_attr`，而 trait 默认实现只识别 `width` / `height`，
> 所以设计器里 `Tooltip { text: {{undo_text}} }` 这类绑定会被**静默丢弃**；现在已补全 override
> 并以 `widget_common_attr` 兜底其余通用属性。
:::

## 相关组件

- [Popup 弹出面板](popup.md)
- [ContextMenu 右键菜单](context_menu.md)
- [Label 文本标签](label.md)
