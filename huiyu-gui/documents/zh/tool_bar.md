# ToolBar 工具栏

## 概述

工具栏（ToolBar）是一排等宽图标/文本按钮的横向集合，常用于承载快捷操作。每个按钮带唯一 `id`，支持图标或文本显示、悬停高亮和禁用置灰。点击命中时返回按钮 `id`。

::: tip 用法
ToolBar 同时支持 **DSL 声明**（`.ui` 中 `ToolBar` + `ToolButton` 子节点）与 **Rust API** 手动构造两种方式。
:::

### DSL 声明（.ui）

```qml
ToolBar {
    width: 400px
    height: 36px
    ToolButton { label: "新建" @click: "on_new" }
    ToolButton { label: "保存" icon: "\u{1F4BE}" @click: "on_save" }
}
```

> `icon` 取首个字符作为图标字形；按钮的 `id` 由 DSL 按出现顺序自动从 0 递增，`@click` 为对应 handler。

## 代码演示

### 构造工具栏

```rust
let mut bar = ToolBar::new(0.0, 40.0, 400.0, 36.0);
bar.add_button("新建", 1);
bar.add_button_with_icon("保存", '💾', 2);
bar.add_button_with_icon("打印", '🖨', 3);
```

### 处理点击与悬停

```rust
if let Some(id) = bar.handle_click(mx, my) {
    match id {
        1 => { /* 新建 */ }
        2 => { /* 保存 */ }
        _ => {}
    }
}
bar.handle_hover(mx, my);   // 更新悬停状态
```

### 禁用按钮

```rust
if let Some(btn) = bar.buttons.iter_mut().find(|b| b.id == 3) {
    btn.set_enabled(false);
}
```

## ToolBar Attributes（DSL）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| width / height | 尺寸 | — | 宽至少 200 / 高 40 |

### ToolButton（子节点）

| 参数 | 说明 | 类型 |
|------|------|------|
| label | 文本标签 | string |
| icon | 图标（取首字符） | string |
| @click | 点击回调 handler 名 | string |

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

## ToolBar API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建工具栏（按钮宽 40、间距 5） | `ToolBar` |
| `add_button(label, id)` | 追加文本按钮 | — |
| `add_button_with_icon(label, icon, id)` | 追加带图标按钮 | — |
| `handle_click(mx, my)` | 命中按钮返回其 `id`，否则 `None` | `Option<usize>` |
| `handle_hover(mx, my)` | 更新各按钮悬停状态 | — |
| `render(render)` | 绘制工具栏 | — |

## ToolBarButton API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(label, id)` | 创建按钮（默认可用） | `ToolBarButton` |
| `with_icon(icon)` | 设置图标字符（链式） | `Self` |
| `set_enabled(enabled)` | 启用 / 禁用 | — |

### ToolBarButton 字段

| 字段 | 说明 | 类型 |
|------|------|------|
| label | 文本标签 | `String` |
| icon | 图标字符（有则优先显示图标） | `Option<char>` |
| id | 按钮唯一标识（点击返回值） | `usize` |
| is_enabled | 是否可用（禁用置灰） | `bool` |
| is_hovered / is_pressed | 悬停 / 按下状态 | `bool` |

::: warning 注意
- 有 `icon` 时显示图标字符，否则显示 `label` 文本。
- 悬停且可用时按钮背景高亮并带蓝色边框；禁用时文字呈灰色、不响应高亮。
:::

## 相关组件

- [Button 按钮](button.md)
- [Menu 菜单栏](menu_bar.md)
