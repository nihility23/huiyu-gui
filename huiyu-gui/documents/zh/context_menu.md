# ContextMenu 右键菜单

## 概述

右键菜单（ContextMenu）是**浮层菜单组件**：经 Overlay 渲染、可**级联任意深度**（菜单项内嵌套子项即子分支，悬停展开）。菜单声明在 `Window` 根部常驻注册，任意组件的 `@contextmenu` 事件（携带窗口坐标）在回调中按名弹出。

与 [MenuBar](menu_bar.md) 同属"数据项 + 自绘"体系：`ContextMenuItem` 是数据项而非真实 Widget，由菜单浮层统一绘制。

## 代码演示

```qml
Window {
    # 触发区：任意组件的 @contextmenu 携带 "x,y" 窗口坐标
    Box {
        id: "ctx_area"
        width: match_parent
        height: 300px
        background-color: #f5f7fa
        @contextmenu: "on_ctx_show_menu"
        Label { text: "在此区域点击右键" }
    }

    # 菜单声明在 Window 根部（浮层，脱离内容流）
    ContextMenu {
        name: "ctx_menu"
        close-on-click-outside: true

        ContextMenuItem { label: "复制" icon: "⧉" shortcut: "Ctrl+C" }
        ContextMenuItem { label: "另存为" }
        ContextMenuItem {
            label: "导出"
            icon: "↧"
            ContextMenuItem { label: "导出为 PDF" }
            ContextMenuItem { label: "导出为 Excel" }
        }
        ContextMenuSeparator {}
        ContextMenuItem { label: "删除" disabled: true }

        # @select 声明在菜单级（非逐项）：任意叶子点击均命中同一回调
        @select: "on_ctx_menu_select"
    }
}
```

```rust
// 回调解析 @contextmenu 的 event.value（"x,y" 窗口坐标）后按名弹出
#[callback]
async fn on_ctx_show_menu(&mut self, event: &Event) {
    if let Some(v) = &event.value {
        let (x, y) = v.split_once(',').map(|(a, b)| (a, b)).unwrap_or(("0", "0"));
        // 演示动态改写菜单项：追加一条临时项后再弹出
        global_api::with_context_menu_by_name("ctx_menu", |menu| {
            menu.items.push(ContextMenuItem::leaf(format!("动态项 {}", menu.items.len())));
        });
        global_api::show_context_menu("ctx_menu", x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0));
    }
}

// 叶子项点击统一命中菜单级 @select 回调：event.value = 被选项 label，
// event.item_index = 根层序号，回调内按标签分发具体动作
#[callback]
async fn on_ctx_menu_select(&mut self, event: &Event) {
    self.status = format!("选中 {}", event.value.as_deref().unwrap_or(""));
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/context_menu.ui` + `huiyu-gui-example/assets/ui/ac/all_components.ui` 根部 `ctx_menu`（启动中心「右键菜单 ContextMenu」分类页，含级联「导出」分支、分割线与禁用项）。

## ContextMenu Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| name | 菜单名，供按名 show / hide | string | — | 空 |
| close-on-click-outside | 点击菜单外是否自动关闭（兼容 bool / string 写法） | boolean | true / false | true |

子节点标签 `ContextMenuItem`（别名 `MenuItem` / `menu-item`）、`ContextMenuSeparator`（别名 `menu-separator` / `menuseparator`，或 MenuItem 声明 `type: "separator"`）。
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

## ContextMenuItem 菜单项

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| label / text | 菜单项文本 | string | 空 |
| icon | 左侧图标字形 | string | 无 |
| shortcut / accelerator / key | 右侧快捷键提示文字（仅展示，不触发） | string | 无 |
| enabled / disabled | 是否可用（false 置灰、不响应悬停与点击、分支不展开） | boolean | true |
| color | 文字颜色 | color | 主题文字色 |
| background-color / bg | 该项背景色（支持渐变） | color | 无 |
| font-size | 字号 | number (px) | 13 |
| font-family | 字体 | string | 主题字体 |
| font-weight / bold | 加粗（`bold` / `true` / `700`） | boolean | false |

事件属性 `@select` 可声明在 **ContextMenu 菜单级**（所有叶子共用一个回调），也**支持逐项声明**：在 `ContextMenuItem` 上写 `@select: "回调名"`（或等价的 `command: "回调名"`），命中该项时优先直投这个回调；未声明的项回落菜单级 `@select`。逐项回调通过事件 `child_handler` 直投，要求视图存在同名 `#[callback]` 方法。

**级联分支**：`ContextMenuItem` 内再嵌套 `ContextMenuItem` 子节点即子分支；父项 label 为空且有子节点时，子节点被提升为平级项。

## ContextMenu Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @select | 点击**叶子项**（声明在菜单上，收起整个菜单） | `event.value` = 被选项 label，`event.item_index` = 根层序号；按菜单声明的回调名命中视图 `#[callback]` |

点击分支项仅展开子面板不派发；分割线不响应；点菜单外关闭不派发。

## 弹出与运行时 API（global_api）

| 函数 | 说明 |
|------|------|
| `show_context_menu(name, x, y) -> bool` | 在窗口坐标 (x, y) 弹出指定菜单（按 `name` 命中，未命中返回 false） |
| `with_context_menu_by_name(name, f) -> bool` | 可变借用菜单动态改写 `items`（自动标脏重绘） |
| `set_context_menu_items(name, items) -> bool` | 整体替换菜单项 |

`ContextMenuItem` 命令式构造器：`leaf(label)` / `separator()` / `branch(label, children)`，链式 `with_icon` / `with_shortcut` / `with_enabled` / `with_color` / `with_background_color` / `with_font_size` / `with_font_family` / `with_bold`。

## 触发方式

任意组件声明 `@contextmenu: "回调名"`，右键时派发事件 `event.value = "x,y"`（窗口坐标），回调内解析坐标后调用 `show_context_menu`。

::: warning 注意
- 菜单须声明在 `Window` 根部：放进 `update_region` 插槽的 ScrollView 片段内将无法被按名命中。
- `shortcut` 仅作**文字展示**，框架不会注册全局快捷键。
- 子面板自动避让：贴父项右缘展开，超屏宽翻转到左侧，超屏高向上夹取。
- 整树重建（切页 / resize）后菜单回到 DSL 声明状态，运行期经 `with_context_menu_by_name` 的动态改写丢失。
:::

## 相关组件

- [MenuBar 菜单栏](menu_bar.md)
- [Popup 弹出面板](popup.md)
- [Tooltip 文字提示](tooltip.md)
- [SpeedDial 悬浮按钮](speed_dial.md)
- [Dropdown 下拉菜单](dropdown.md)
