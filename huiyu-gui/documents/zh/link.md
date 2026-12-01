# Link 文字链接

## 概述

文字链接（Link）是一组文字形式的超链接操作，用于引导用户跳转或触发动作。相比按钮，它更轻量、更适合嵌入文本流中。支持多种语义类型、下划线开关、禁用状态，以及悬停自动变色。

## 代码演示

### 基础用法

`text` 定义链接文字，`@click` 绑定点击回调。

```qml
Link {
    text: "查看更多"
    width: 90px
    height: 32px
    @click: "on_link_click"
}
```

```rust
#[callback]
async fn on_link_click(&mut self) {
    info!("[link] 链接被点击");
}
```

### 语义类型

`type` 属性设置链接的主题色，悬停时自动向亮色过渡（`default` 悬停变主色蓝）。

```qml
Link { text: "默认"   type: "default" }
Link { text: "主要"   type: "primary" }
Link { text: "成功"   type: "success" }
Link { text: "信息"   type: "info" }
Link { text: "危险"   type: "danger" }
Link { text: "警告"   type: "warning" }
```

### 下划线与禁用

`underline: false` 隐藏下划线；`disabled: true` 置灰且不可点击。

```qml
Link {
    text: "无下划线"
    underline: false
    type: "primary"
}
Link {
    text: "已禁用"
    disabled: true
}
```

### 图标与自定义颜色

`icon` 在文字前绘制一个图标字形；`color` 显式覆盖文字颜色（优先级高于 `type`）。

```qml
Link {
    text: "编辑"
    icon: "✎"
    type: "primary"
}
Link {
    text: "自定义色"
    color: "#ff5500"
}
```

### 外链跳转（href / target）

配置 `href` 后，点击链接会**自动**按平台语义打开目标地址，无需业务回调参与（`@click` 仍会同时派发，可叠加处理）：

| 平台 | 行为 |
|------|------|
| Desktop | 调起系统**默认浏览器**打开 `href`（`target` 不参与分支，由浏览器自行呈现） |
| Web | 按 `target` 分流：空/`_self` → 当前页跳转；`_blank`/具名 target → `window.open` 开新标签页（弹窗被拦截时降级为同页跳转） |
| Android / iOS | 暂不支持，无任何操作（安全 no-op） |

```qml
Link {
    text: "新标签页打开官网"
    href: "https://gitee.com"
    target: "_blank"
    type: "primary"
}
Link {
    text: "当前页打开官网"
    href: "https://gitee.com"
    target: "_self"
}
```

> 实现机制：跳转统一经 core 的平台能力槽 `BrowserOps` 分发——Web 由 backend 注入
> web-sys 实现；桌面为内建回退（explorer / open / xdg-open）；移动端不注入也不回退。

## Link Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| text | 链接文字 | string | — | — |
| type | 语义主题色 | string | default / primary / success / info / danger / warning | default |
| underline | 是否显示下划线 | boolean | true / false | true |
| disabled | 是否禁用（置灰、不可点击） | boolean | true / false | false |
| icon | 文字前的图标字形 | string | — | — |
| href | 跳转地址；非空时点击自动打开（见「外链跳转」） | string | — | — |
| target | 跳转方式（仿 HTML target，配合 `href`）：`_blank` 新标签页（仅 Web 有意义），空/`_self` 当前页；桌面由默认浏览器呈现，移动端忽略 | string | _blank / _self / 具名 | — |
| color | 显式文字颜色，覆盖 `type` | string | 颜色值 | — |
| font-size | 文字字号 | number (px) | — | 14 |
| width / height | 点击命中区域尺寸 | number (px) | — | — |

运行期可通过 `set_widget_attr` 动态修改：`text` / `type` / `underline` / `disabled` / `color` / `href` / `target` / `font-size`。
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

## Link Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @click | 链接点击时触发（禁用状态不触发）；若配置了 `href`，跳转在点击时自动执行，与本回调并行 | 可无参，或接收 `&Event`（含 `widget_id`） |

## 相关组件

- [Button 按钮](button.md)
- [Label 文本标签](label.md)
