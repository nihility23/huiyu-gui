

# Switch 开关

## 概述

开关（Switch）用于在两种状态（开 / 关）之间切换，视觉上比复选框更强调"当前状态"。

## 代码演示

### 基础用法

```qml
Switch {
    width: 60px
    height: 36px
    checked: true
    @change: "on_switch_change"
}
```

```rust
#[callback]
async fn on_switch_change(&mut self, event: &Event) {
    info!("[zoo] Switch toggled");
}
```

### 自定义开启色

```qml
Switch {
    width: 60px
    height: 36px
    color: #4caf7d        # 开启态轨道颜色
}
```

### 多色示例

同一行并排放多个不同颜色的开关，用于对照 `color` 的效果：

```qml
HLayout {
    width: match_parent
    height: wrap_content
    space: 24px
    v-align: center
    Switch { checked: true width: 60px height: 32px @change: "on_switch_change" }
    Switch { checked: true color: #4caf7d width: 60px height: 32px @change: "on_switch_change" }
    Switch { checked: true color: #e6a23c width: 60px height: 32px @change: "on_switch_change" }
    Switch { checked: true color: #f56c6c width: 60px height: 32px @change: "on_switch_change" }
    Switch { checked: true color: #8e44ad width: 60px height: 32px @change: "on_switch_change" }
}
```

### 尺寸

绘制尺寸不等于 `width` / `height`：胶囊高取 `height / 2`、宽取 `width × 2/3`（下限分别为 12px / 24px），再在布局区域内水平垂直居中；滑块直径 = 胶囊高 − 4px。故同样的 `width` / `height` 可得到三档观感：

```qml
Switch { checked: true color: #409eff width: 44px height: 24px }
Switch { checked: true color: #409eff width: 60px height: 32px }
Switch { checked: true color: #409eff width: 80px height: 44px }
```

::: tip 颜色作用范围
- `color` 只作用于**选中态**轨道；选中态 hover 时各通道再 ×1.15 提亮。
- `inactive-color` 作用于**未选中态**轨道；未选中 hover 时在同一色基础上 ×1.15 提亮，未配置则退回内置灰（`#5a5a60`，hover `#787880`）。滑块恒为白色 —— 因此给一个未选中的 Switch 设 `color` 看不到效果，切换为开后才生效。
:::

### 附加文字（标签在胶囊外侧）

`active-text` / `inactive-text` 是**同一对**文案的两个状态：开态显示 `active-text`、关态显示 `inactive-text`，且永远只显示一侧。默认（不写 `inline-text`）文字画在胶囊**外部** —— 开态贴右、关态贴左，`width` 只约束胶囊本体，标签画在盒外：

```qml
Switch {
    checked: true
    active-text: "开"
    inactive-text: "关"
    width: 60px
    height: 32px
    font-size: 16px
    text-color: #303133
    @change: "on_switch_change"
}
```

`active-image` / `inactive-image` 同理，为两侧标签配一张图（图片在左、文字在右，按轨道高等比缩放）。因外部标签会随开关换到另一侧，增量重清单刷不清旧像素，框架在切换时会自动强制一次全量重绘防残影。

### 内联文字 inline-text

`inline-text: true`（别名 `inline-prompt`，Element 风格写法）把同一对 `active-text` / `inactive-text` 改画进胶囊**内部**、与滑块分居两侧：开态滑块在右、文字贴左内缘；关态滑块在左、文字贴右内缘。

与外部标签模式的**几何口径不同**：内联模式下**布局盒即胶囊**，不再取 `height / 2`、`width × 2/3`（否则你得写 1.5 倍宽，反直觉）；盒高不足 `font-size + 8` 时自动兜底，文字纵向居中。

```qml
Switch { inline-text: true active-text: "是" inactive-text: "否" width: 76px height: 28px @change: "on_switch_change" }
```

宽度有两种行为：

- 写固定 `width`：胶囊止于该宽，文字放不下时**自动以省略号截断**，绝不越出胶囊。
- 省略 `width` 或写 `width: wrap_content`：胶囊按文字**实测宽度**自适应撑开、完整显示；且宽度取开 / 关两态文字较长者，故切换时胶囊不跳宽。

```qml
HLayout {
    width: match_parent
    height: wrap_content
    space: 24px
    v-align: center
    # 关态自定义底色 + 内联单字符
    Switch { inline-text: true inactive-color: #f56c6c active-text: "Y" inactive-text: "N" width: 76px height: 28px }
    # 固定宽 100px 装不下「完整展示多个内容」→ 截断为「完整展…」（本行用的是别名 inline-prompt）
    Switch { inline-prompt: true checked: true active-text: "完整展示多个内容" inactive-text: "否" width: 100px height: 28px }
    # wrap_content → 按文字撑开，完整显示
    Switch { inline-text: true checked: true color: #4caf7d active-text: "完整展示多个内容" inactive-text: "否" width: wrap_content height: wrap_content }
}
```

内联文字压在色块上，缺省为**白色**，可用 `text-color` 覆写；字号取 `font-size`（缺省 14）。

放进**自绘容器**（ScrollView / Tab / Table / Tree / Dialog / Drawer / FloatLayout / Splitter）里口径不变：

```qml
ScrollView {
    width: match_parent
    height: 76px
    HLayout { width: match_parent height: wrap_content space: 24px v-align: center padding: 12px
        # 容器不再把 wrap_content 当成「没写宽度」落到 80×40
        Switch { inline-text: true checked: true color: #409eff active-text: "ScrollView 内自适应" inactive-text: "否" width: wrap_content height: wrap_content }
        Switch { inline-text: true active-text: "开" inactive-text: "关" width: 76px height: 28px }
        Button { text: "Button 也按文字撑开" width: wrap_content height: 28px }
    }
}
```

::: warning 内联模式的两点边界
- 内联文字属于胶囊内部内容（胶囊每帧整块重画），因此切换**不再**触发全量重绘；而 `active-image` / `inactive-image` 仍画在胶囊外部，与 `inline-text` 同时配置时图片依旧在两侧。
- `active-text` / `inactive-text` 若写成 `{{字段}}` 绑定，布局阶段读不到字面量、`wrap_content` 的盒宽估算会退回缺省值；此时渲染侧仍会按实测字宽把胶囊撑开（保证不截断），但**兄弟组件可能与之重叠**。文字来自运行期绑定时，请显式给固定 `width` 并接受截断，或为 Switch 留足间距。
:::

## Switch Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| checked | 初始是否开启 | boolean | true / false | false |
| color | 开启态轨道颜色 | string | 颜色值 | 主题色 |
| inactive-color | 未选中态轨道颜色 | string | 颜色值 | `#5a5a60` |
| active-text | 开启态标签文字 | string | — | — |
| inactive-text | 关闭态标签文字 | string | — | — |
| active-image / inactive-image | 开启 / 关闭态标签图片路径 | string | 资源路径 | — |
| text-color | 标签文字颜色 | string | 颜色值 | 外部模式 `#606266`、内联模式白色 |
| font-size | 标签文字字号（外部与内联共用） | number (px) | — | 14 |
| inline-text | 文字画在胶囊**内部**、与滑块分居两侧 | boolean | true / false | false |
| inline-prompt | `inline-text` 的别名（Element 风格） | boolean | true / false | false |
| width / height | 开关尺寸；内联模式下即胶囊尺寸，`wrap_content` 按文字撑开 | number (px) / wrap_content | — | 见下文备注 |

::: tip width / height 的四种取值含义
- 外部标签模式：`width` / `height` 是**布局盒**，胶囊按 `×2/3`、`÷2` 缩水并在盒内居中。
- 内联模式 + 固定 px：盒即胶囊，文字放不下则截断。
- 内联模式 + `wrap_content`：盒按文字实测宽度撑开（高 = `font-size + 8`）。
- 未启用内联文字时 `wrap_content` 仍回退到历史缺省 100 / 50（零回归）。

另：`wrap_content` 在**自绘容器内**（ScrollView / List / Table / Tab / Tree / Dialog / Drawer /
FloatLayout / Splitter）与顶层同口径。这些容器不复用主布局引擎，历史上把 `wrap_content`
当成「没写该属性」一律落到 80×40 之类的魔法缺省，于是同一段声明放进容器就被压扁；
现统一经 `layout_util::size_or` 走与主引擎同一份内容测量。
:::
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

## Switch Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @change | 点击开关、开/关状态**发生改变**时触发 | `event.value.as_bool()` = 新状态（true/false）；`event.widget_id` |

::: warning 注意
- 仅当切换前后 `checked` 不同才派发 `@change`。Switch 无 `@click` / `@focus` / `@blur`。
- 与 CheckBox 不同：源码中 Switch 的点击处理**未做 disabled 拦截**，若需禁用请自行在回调中判断。
:::

## 运行时方法（命令式）

| 方法 | 说明 |
|------|------|
| `set_checked(bool)` | 运行期设置开关态 |
| `toggle()` | 切换开关 |
| `checked`（字段） | 直接读取当前状态 |
| `set_active_text(&str)` / `set_inactive_text(&str)` | 运行期改标签文字 |
| `set_active_image(&str)` / `set_inactive_image(&str)` | 运行期改标签图片（设置即解码缓存） |
| `set_widget_attr(id, "color", ..)` | 动态改开启态颜色 |
| `set_widget_attr(id, "inline-text" / "font-size" / "text-color", ..)` | 动态切内联模式、改字号与文字色 |

::: tip 运行期开内联文字
`inline-text` 为 `{{}}` 绑定回填时，只改组件字段、不会重跑布局测量（`auto_width` 也只由工厂臂根据 DSL 的 `width` 形态判定）。因此运行期把文字从外部搬到内部时，请同时用 `set_widget_attr(id, "width", ..)` 给定宽度，或重建该组件。
:::

## 相关组件

- [Checkbox 多选框](checkbox.md)
- [Radio 单选框](radio.md)
