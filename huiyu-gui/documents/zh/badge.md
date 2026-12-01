# Badge 徽标

## 概述

徽标（Badge）用于包裹任意内容（图标、文本、按钮等），并在其**角上**（默认右上角）显示一个标记（数字 / 文字 / 小圆点），常见于消息计数、未读提醒等场景。实现参照 Element UI 的 Badge：默认标记中心对齐内容右上角，向上、向右各溢出半个标记尺寸。标记的展示内容、文字/描边配色、定位角与偏移均可自定义。

Badge 是一个**容器**：它的子组件由 Badge 内部创建并渲染（不进入全局组件注册表），以此保证"先画内容、后画徽标标记"的层级顺序。

## 代码演示

### 基础用法

`value` 为徽标显示内容，内部包裹一段 `Label` 作为被标注的内容。

```qml
Badge {
    width: 60px
    height: 36px
    value: "3"
    background-color: #1e1e23
    Label {
        text: "Inbox"
        width: match_parent
        height: match_parent
        h-align: center
        v-align: center
    }
}
```

### 最大值溢出

`max` 为**可选**：默认不设置时，`value` 数字原样显示（不再自动截断为 99+）。仅当显式设置 `max` 且 `value` 为数字并超过 `max` 时显示 `{max}+`（下例 value=128 > max=99，显示 `99+`）。

```qml
Badge {
    value: "128"
    max: 99
    Label { text: "Messages" }
}
```

### 小圆点

`is-dot: true` 时以 8px 实心圆点显示，忽略 `value` 文本，适合"仅提示有无"的场景。

```qml
Badge {
    is-dot: true
    Label { text: "Todo" }
}
```

### 主题类型

`type` 指定徽标背景色，可选 `primary` / `success` / `warning` / `error` / `info`（默认 `error` 红色）。`error` 与历史别名 `danger` 同色，值大小写不敏感。

```qml
Badge {
    value: "5"
    type: success
    Label { text: "Done" }
}
```

### 自定义展示内容

标记内容完全可自定义：`value` 可为任意文本（数字 / `"New"` / `"共 8 条"`），并用 `prefix` / `suffix` 在核心内容两侧拼接装饰文案（`max` 溢出只作用于中间的 `value` 数字部分）。

```qml
# 显示「共 8 条」
Badge {
    value: "8"
    prefix: "共 "
    suffix: " 条"
    type: primary
    Label { text: "Records" }
}
```

### 定位角与偏移

`corner` 决定标记锚定到内容的哪个角，可选 `top-right`（默认）/ `top-left` / `bottom-right` / `bottom-left`；`offset-x` / `offset-y` 在锚点基础上再叠加像素偏移（正数分别向右、向下）。

```qml
Badge {
    value: "1"
    corner: bottom-left
    offset-x: 4px
    Label { text: "Todo" }
}
```

### 标记偏移与字号

`offset-x` / `offset-y` 在 `corner` 锚点基础上再叠加像素偏移（负值向内收）；`font-size` 调整标记文字字号，标记胶囊高度随字号自适应。

```qml
Badge {
    value: "6"
    type: primary
    offset-x: 8px
    offset-y: 8px
    font-size: 16px
    Label { text: "Inbox" }
}
```

### 隐藏标记与零值

`hidden: true` 只隐藏标记、包裹的内容照常显示；`show-zero: true` 时 `value` 为 `0` 隐藏标记（默认 `false`，即 `value` 为 `0` 仍显示 `0`），无论哪种取值子组件都照常显示。

```qml
# 内容照常显示，不画标记
Badge {
    value: "99"
    hidden: true
    Label { text: "Inbox" }
}

# 计数为 0 时不显示标记
Badge {
    value: "0"
    show-zero: true
    Label { text: "Comments" }
}
```

### 包裹图标

内容可以是 `Image` 等任意组件，标记锚定内容右上角并溢出绘制；只需「提示有无」时配合 `is-dot` 用小圆点。

```qml
Badge {
    width: 44px
    height: 40px
    is-dot: true
    Image { src: "assets/image/notice.png" width: match_parent height: match_parent fit: contain }
}
```

### 文字颜色与描边

`text-color` 自定义标记文字色（默认白色）；`border-color` 设置后启用描边（配合 `border-width`，缺色回退白色）。

```qml
Badge {
    value: "99"
    color: #fde2e2
    text-color: #303133
    border-color: #f56c6c
    border-width: 2px
    Label { text: "Hot" }
}
```

### 自定义颜色

`color` 直接指定徽标背景色，覆盖 `type` 主题色。

```qml
Badge {
    value: "New"
    color: #7c3aed
    Label { text: "Feature" }
}
```

### 交互内容 + 动态计数

Badge 可包裹可交互的 `Button`；`value` 支持 `{{}}` 绑定，随模型字段动态更新。内部 `Button` 的 `@click` 经 Badge 转发，以子组件自身 id 派发事件。

```qml
Badge {
    width: 96px
    height: 36px
    value: {{badge_count}}
    type: primary
    background-color: #1e1e23
    Button {
        text: "Click +1"
        width: match_parent
        height: match_parent
        @click: "on_badge_click"
    }
}
```

```rust
#[callback]
async fn on_badge_click(&mut self) {
    // badge_count 为模型字段，绑定推送到 Badge.value
    let count: i64 = self.badge_count.parse().unwrap_or(0);
    self.badge_count = (count + 1).to_string();
}
```

## Badge Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| value | 徽标显示内容 | string | — | `""`（空则不显示标记） |
| max | 最大值，`value` 为数字且超过时显示 `{max}+`（不设置则不截断） | number | — | — |
| is-dot | 是否以小圆点显示 | boolean | true / false | false |
| hidden | 是否隐藏标记（内容仍显示） | boolean | true / false | false |
| type | 主题类型 | string | primary / success / warning / error / info | error |
| show-zero | 设为 true 时 `value` 为数字 0 隐藏标记（子组件仍显示） | boolean | true / false | false |
| color | 自定义徽标背景色（覆盖 `type`） | string | 颜色值 | — |
| prefix | 标记内容前缀文本（拼在 `value` 前） | string | — | `""` |
| suffix | 标记内容后缀文本（拼在 `value` 后） | string | — | `""` |
| corner | 标记定位角 | string | top-right / top-left / bottom-right / bottom-left | top-right |
| offset-x | 标记水平偏移（正数向右，px） | number (px) | — | 0 |
| offset-y | 标记垂直偏移（正数向下，px） | number (px) | — | 0 |
| text-color | 标记文字颜色 | string | 颜色值 | 白色 |
| border-color | 标记描边颜色（设置后启用描边） | string | 颜色值 | — |
| border-width | 标记描边宽度（px） | number (px) | — | 0 |
| font-size | 徽标文字字号 | number (px) | — | 12 |
| background-color | 组件背景色（增量重绘时清除残影） | string | 颜色值 | — |

主题色对照：`primary` #409EFF、`success` #67C23A、`warning` #E6A23C、`info` #909399、`error` #F56C6C（别名 `danger` 与之同色）。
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

## Badge Events

Badge 本身不响应点击、不派发事件。交互事件由被包裹的子组件（如 `Button`）通过 Badge 转发，以**子组件自身 id** 派发（如子 `Button` 的 `@click`）。

::: warning 注意
- 标记是否显示遵循：`hidden` 为真 → 不显示；`is-dot` 为真 → 显示圆点；`value` 与 `prefix`、`suffix` 全为空 → 不显示；`show-zero` 为真且 `value` 是数字 0 → 不显示标记（默认 `show-zero` 为假时 value=0 仍显示）。
- `max` 为可选，未设置时不对数字做截断（原样显示）；设置后溢出仅对**可解析为整数**的 `value` 生效，非数字 `value`（如 `"New"`）原样显示，且 `prefix`/`suffix` 仍会拼在其两侧。
- `corner` 默认 `top-right`（相对内容右上溢出），选择其它角时标记改锚定对应角；`offset-x`/`offset-y` 在锚点上叠加偏移。
- 运行时可经 `{{}}` 绑定动态更新的属性为：`value`、`max`、`is-dot`、`hidden`、`show-zero`、`type`、`color`、`prefix`、`suffix`、`corner`、`offset-x`、`offset-y`、`text-color`、`border-color`、`border-width`、`font-size`。
- 标记会溢出子组件自身矩形（默认向上、向右各约半个标记尺寸；选其它角则向对应方向溢出）；在 ScrollView 等容器内做局部重绘时，裁剪区已自动扩展至标记包围盒，避免标记被裁。扩展量按「相对组件矩形的越界量」计算，容器滚动后同样成立——否则滚动状态下改 `value`/`type` 只会重绘与内容交叠的那半截，溢出到组件之外的部分会停在旧值。
- 放进 ScrollView 等滚动内容里时，包裹的内容与标记**一起**随内容滚动：容器每帧只平移 Badge 本身，内部内容子件由 Badge 在渲染时按同一位移跟随，滚动后文字不会钉在原位置。
:::

## 内容子件按 id 寻址

Badge 的内容子件由工厂在 Badge 内部建出、**不进主注册表**，但**只要写了 `id:`，就能被**
`global_api::with_widget_by_id` / `with_widget_by_id_in_view` / `peek_widget_by_id` 命中
Badge 在构建时把模板的 `id:` 记进 `Widget::inner_dsl_entries` 明细交出
（不要求子件覆写 `Widget::dsl_id`，`Label` / `Image` 这类 tag 同样适用），内容里再嵌
Tab 页 / ScrollView / Splitter 等容器时逐层递归覆盖。内容子件不在脏区体系内（由 Badge
连着内容一起画），命中后走整帧重绘。

```qml
Badge {
    id: user_badge
    value: {{unread_count}}
    Label { id: user_label text: "用户名 ▾" }   // 具名子件可被命令式刷新
}
```

```rust
// 登录后把占位文案换成当前登录人（此前这条恒不命中，顶栏只能显示静态文案）
global_api::with_widget_by_id::<Label, _>("user_label", |l| l.set_text("系统管理员 ▾"));
```

## id 的生命周期与失效口径

- **改 `value` / 标记样式不失效**：这些只动 Badge 自身字段，不重建内容子件。
- **重建子件（`set_children`）后失效**：整树重建（视图导航、resize、`hidden` 切换）会按 DSL 重新
  收集内容子件并整体替换 id 明细 ⇒ 旧 id 立即失效，不会指向已丢弃的子件（门禁
  `with_widget_by_id_hits_badge_content_child`）。
- **落空会告警一次**：按 id 寻址在所有视图都没命中时打一条 `warn!`（同一 `(范围, 类型, id)` 只报
  一次），提示两种可修正成因：`id:` 拼写不符；或该件的宿主未实现 `inner_dsl_entries`。改造前这里
  完全静默，业务只能拿返回的 `false` 自己猜。

## 相关组件

- [Label 文本标签](label.md)
- [Button 按钮](button.md)
- [Image 图片](image.md)
- [ScrollView 滚动容器](scrollview.md)
