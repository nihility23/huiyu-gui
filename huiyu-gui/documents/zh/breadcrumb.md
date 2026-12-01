# Breadcrumb 面包屑

## 概述

面包屑（Breadcrumb）用于展示当前页面在层级结构中的位置，并提供快速返回上层的路径导航。它由一系列**导航项**（`BreadcrumbItem`）和项之间的**分隔符**组成，最后一项以普通文本色显示（当前位置），其余项以链接色（蓝色）显示。

::: tip 用法
Breadcrumb 同时支持 **DSL 声明**（`.ui` 中以 `Breadcrumb` 标签 + `BreadcrumbItem` 子节点）与 **Rust API** 手动创建两种方式。
:::

### DSL 声明（.ui）

```qml
Breadcrumb {
    width: 400px
    separator: "/"
    BreadcrumbItem { label: "首页" href: "/" }
    BreadcrumbItem { label: "用户管理" href: "/user" }
    BreadcrumbItem { label: "详情" }    # 最后一项无 href（当前位置）
}
```

## 代码演示

### 构造并添加导航项

```rust
let mut bc = Breadcrumb::new(20.0, 40.0);
bc.add_item("首页", Some("/"));
bc.add_item("用户管理", Some("/user"));
bc.add_item("详情", None);          // 最后一项通常无链接
```

### 批量添加（无链接）

```rust
let mut bc = Breadcrumb::new(20.0, 40.0);
bc.add_items(vec!["首页", "订单", "订单详情"]);
```

### 自定义分隔符

```rust
bc.set_separator("/");
```

### 处理点击

`handle_click` 命中某个导航项时返回其索引，据此做路由跳转。

```rust
if let Some(index) = bc.handle_click(mx, my) {
    let items = bc.get_items();
    if let Some(Some(href)) = items.get(index).map(|it| it.href.as_ref()) {
        // 跳转到 href
    }
}
```

### 绘制

```rust
bc.render(&mut *render);
```

## Breadcrumb Attributes（DSL）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| separator | 项之间分隔符 | string | `"›"` |
| width / height | 尺寸 | — | 宽至少 200 / 高 30 |

### BreadcrumbItem（子节点）

| 参数 | 说明 | 类型 |
|------|------|------|
| label | 导航项文本 | string |
| href | 关联链接（可省，最后一项常省） | string |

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

## Breadcrumb API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y)` | 在坐标 `(x, y)` 创建面包屑，分隔符默认 `"›"` | `Breadcrumb` |
| `add_item(label, href)` | 追加一个导航项，`href` 为 `Option<&str>` 链接 | — |
| `add_items(items)` | 批量追加多个纯文本项（均无链接） | — |
| `set_separator(separator)` | 设置项之间的分隔符文本 | — |
| `handle_click(mx, my)` | 命中导航项返回其索引，否则 `None` | `Option<usize>` |
| `get_items()` | 获取全部导航项引用 | `&[BreadcrumbItem]` |
| `get_item_count()` | 获取导航项数量 | `usize` |
| `clear()` | 清空所有导航项 | — |
| `render(render)` | 绘制面包屑 | — |

## BreadcrumbItem

| 字段 | 说明 | 类型 |
|------|------|------|
| label | 导航项显示文本 | `String` |
| href | 关联链接地址（可选） | `Option<String>` |

::: warning 注意
- 绘制时最后一项使用浅灰文字（当前位置），其余项使用蓝色链接文字，分隔符为灰色。
- 命中测试基于文本宽度估算，项高度固定为约 20px；如需精确布局请在容器内配合定位使用。
:::

## 相关组件

- [Tab 标签页](tab.md)
- [Menu 说明](menu_bar.md)
