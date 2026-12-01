# MenuBar 菜单栏

## 概述

菜单栏（MenuBar）是位于界面顶部的水平菜单条，由若干**顶级菜单**组成，每个顶级菜单可携带一个**下拉子菜单**。子菜单项支持普通项、复选框项、单选框项和分隔线，并可显示快捷键。点击顶级菜单展开对应子菜单，点击子项返回其索引。

::: tip 用法
MenuBar 同时支持 **DSL 声明**（`.ui` 中 `MenuBar` + `Menu`/`MenuItem` 子节点）与 **Rust API** 手动构造两种方式。
:::

### DSL 声明（.ui）

```qml
MenuBar {
    width: 800px
    theme: light               # light → 融入浅色顶部；默认深色
    Menu {
        label: "文件"
        MenuItem { label: "新建" shortcut: "Ctrl+N" @click: "on_new" }
        MenuItem { label: "打开" shortcut: "Ctrl+O" @click: "on_open" }
    }
}
```

> 子菜单项的 `@click` 作为 handler 名随 `MenuItem` 一起注册，点击时派发。分隔线/复选/单选等高级型态仍需 Rust API 构造。

## 代码演示

### 构造菜单栏

```rust
let mut bar = MenuBar::new(0.0, 0.0, 800.0);

let file_menu = MenuItem::new("文件").with_submenu(vec![
    MenuItem::new("新建").with_shortcut("Ctrl+N"),
    MenuItem::set_separator(),
    MenuItem::new("打开").with_shortcut("Ctrl+O"),
    MenuItem::new("退出"),
]);
let view_menu = MenuItem::new("视图").with_submenu(vec![
    MenuItem::new("工具栏").set_checkbox(),
    MenuItem::new("状态栏").set_checkbox(),
]);

bar.add_menu(file_menu);
bar.add_menu(view_menu);
```

### 处理点击

```rust
if let Some((menu_index, item_index)) = bar.handle_click(mx, my) {
    match item_index {
        Some(i) => { /* 选中了 menus[menu_index] 的第 i 个子项 */ }
        None => { /* 展开/切换了顶级菜单 menu_index */ }
    }
}
```

## MenuBar Attributes（DSL）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| theme | 主题（`light` 融入浅底） | string | 深色 |
| width | 菜单栏宽度（未给时回退 200） | number (px) | — |

### Menu / MenuItem（子节点）

| 参数 | 说明 | 适用 |
|------|------|------|
| label | 菜单/子项文本 | Menu / MenuItem |
| shortcut | 快捷键文本 | Menu / MenuItem |
| @click | 子项点击回调 handler 名 | MenuItem |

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

## MenuBar API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width)` | 创建菜单栏，高度固定 30 | `MenuBar` |
| `add_menu(menu)` | 追加一个顶级菜单 | — |
| `open_menu_at_index(index)` | 展开指定顶级菜单 | — |
| `close_menu()` | 关闭当前展开的子菜单 | — |
| `handle_click(mx, my)` | 处理点击，返回 `(顶级菜单索引, 可选子项索引)` | `Option<(usize, Option<usize>)>` |
| `get_menus()` / `get_menu_count()` | 获取菜单项 / 数量 | `&[MenuItem]` / `usize` |
| `render(render)` | 绘制菜单栏及展开的子菜单 | — |

## MenuItem API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(label)` | 创建普通菜单项（`enabled` 默认 `true`） | `MenuItem` |
| `with_shortcut(shortcut)` | 设置快捷键文本（链式） | `Self` |
| `with_submenu(items)` | 设置子菜单项列表（链式） | `Self` |
| `set_checkbox()` | 标记为复选框项（链式） | `Self` |
| `set_radio()` | 标记为单选框项（链式） | `Self` |
| `set_separator()` | 创建一个分隔线项（静态方法） | `MenuItem` |

### MenuItem 字段

| 字段 | 说明 | 类型 |
|------|------|------|
| label | 显示文本 | `String` |
| item_type | 项类型 | `MenuItemType` |
| enabled | 是否可用（禁用呈灰色） | `bool` |
| checked | 是否勾选（复选/单选） | `bool` |
| shortcut | 快捷键文本 | `Option<String>` |
| submenu | 子菜单项 | `Option<Vec<MenuItem>>` |

**MenuItemType**：`Normal` / `Checkbox` / `Radio` / `Separator`。

::: warning 注意
- 顶级菜单宽度按 `label 字符数 × 10 + 20` 估算，子菜单面板宽度固定 150、项高 25。
- 分隔线项不可点击、无文本。
- 复选/单选的 `checked` 状态需在业务侧自行翻转后重绘。
:::

## 相关组件

- [Tree 树形控件](tree.md)
- [ToolBar 工具栏](tool_bar.md)
- [Dropdown 下拉菜单](dropdown.md)
- [ContextMenu 右键菜单](context_menu.md)
