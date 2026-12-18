# SpeedDial 悬浮按钮

## 概述

悬浮按钮（Speed-Dial，即 Floating Action Button）是常驻浮于内容之上的**圆形触发钮**：不占布局、声明在 `Window` 根部，经 Overlay 常驻渲染；点击触发钮以**非模态 Overlay** 展开一组子项（数据项 + 自绘，仿 [ContextMenu](context_menu.md)），再点触发钮或点外部收起。按下触发钮后轻点为开合、拖动则移动 FAB 位置（位移阈值 4px）。

显隐是组件自身能力：`visible` 支持 `{{字段}}` 绑定，模型字段变化后框架在绑定重放中**仅在状态跃变时**注册/注销常驻 Overlay（见 §显隐控制），业务侧无需在 `on_update` 里逐帧比对、按名命令式调用 show/hide。

与 [FloatLayout](float_layout.md)（悬浮面板）互补：SpeedDial 承载「一组快捷动作」，FloatLayout 承载「可交互内容区」。

## 代码演示

```qml
Window {
    # ... 页面内容
    SpeedDial {
        name: "sd_linear"
        visible: false
        position: "bottom-right"
        width: 56px
        height: 56px
        icon: "+"
        background-color: #2196F3
        icon-color: #ffffff
        direction: up
        arrangement: linear
        item-shape: circle
        item-size: 44px
        spacing: 12px
        SpeedDialItem { icon: "★" @click: "on_sd_fav" }
        SpeedDialItem { icon: "✎" @click: "on_sd_edit" }
        SpeedDialItem { icon: "⚙" enabled: false }
    }
}
```

```rust
// 子项 @click 回调名经事件 value 路由命中视图上的同名 #[callback]
#[callback]
async fn on_sd_fav(&mut self) { self.speed_dial_status = "收藏（on_sd_fav）".to_string(); }
```

## 显隐控制

**首选声明式**：`visible: {{字段}}` 绑定模型 bool 字段，切页/改状态时只改字段，框架在回调后的绑定重放中自动注册/注销 Overlay。

```qml
SpeedDial {
    name: "sd_linear"
    visible: {{speed_dial_shown}}   # 随模型字段显隐，无需任何命令式调用
    # ...
}
```

```rust
// 切换分类页时只置字段：UpdateRegion 的绑定重放会据此同步 FAB 显隐
fn apply_category(&mut self, index: usize) {
    self.speed_dial_shown = PAGES.get(index).map(|p| *p == "ac/speed_dial").unwrap_or(false);
    huiyu_gui::core::common::global_api::get_instance().update_region_from_view("content_slot", PAGES[index]);
}
```

按名命令式 API（`show_speed_dial_by_name` 等）仅用于无法用模型字段表达的临时触发场景。

完整示例见 `huiyu-gui-example/assets/ui/ac/speed_dial.ui`（说明页片段）+ `huiyu-gui-example/assets/ui/ac/all_components.ui` 壳根部三个 FAB（`sd_linear` 线性圆钮 / `sd_pill` 胶囊+面板底 / `sd_grid` 网格排布，启动中心「悬浮按钮 SpeedDial」分类页）。

## SpeedDial Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| name | 组件名，供按名 show / hide / toggle | string | — | 空 |
| id | DSL 字符串标识 | string | — | 空 |
| visible | 是否显示（控制常驻 Overlay 注册/注销），兼容 `true` / `"true"` 两种写法；支持 `{{字段}}` 绑定 | boolean | true / false | false |
| width / height | 触发钮尺寸 | number (px) | — | 56 |
| position | 九宫格定位（浮层通用，见 ReadMe §4.1） | string | center / top-left / … / bottom-right | — |
| icon | 触发钮图标字形（emoji / unicode 符号）；默认 `+` 与展开态 `×` 为矢量线条绘制，粗细随按钮尺寸缩放，自定义字符串走文本字形 | string | — | `+` |
| background-color | 触发钮背景色 | color | — | `#2196F3` |
| icon-color | 触发钮图标颜色 | color | — | 白色 |
| direction | 子菜单展开方向 | string | `up` / `down` / `left` / `right` | up |
| arrangement | 子项排布方式 | string | `linear` / `grid`（纵向 2 列 / 横向 2 行） | linear |
| item-shape | 子项外观 | string | `circle`（纯图标圆钮）/ `pill`（图标+文字胶囊） | circle |
| item-size | 子项尺寸（圆直径 / 胶囊高度） | number (px) | — | 40 |
| item-width | 子项宽度（仅 pill 生效） | number (px) | — | 110 |
| spacing | 子项间距 | number (px) | — | 12 |
| show-panel-bg | 是否绘制子菜单圆角背景面板 | boolean | true / false | false |
| panel-bg-color | 面板背景色 | color | — | 白色 94% 不透明 |
| panel-radius | 面板圆角半径 | number (px) | — | 16 |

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

## SpeedDialItem 子项

子节点标签 `SpeedDialItem`（亦兼容 `SpeedDial-Item`），为**数据项**而非真实 Widget（仿 MenuBar 菜单项，由浮层自绘）：

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| label / text | 文本标签（pill 形状显示于图标右侧；circle 可留空） | string | 空 |
| icon | 图标字形 | string | 无 |
| enabled / disabled | 是否可用（false 置灰、悬停不高亮、点击不派发） | boolean | true |
| background-color | 子项背景覆盖色 | color | 内置浅灰 |
| @click | 点击该子项派发的回调名 | string | — |

## SpeedDial Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击展开的子项（收起子菜单的同时） | `event.value` = 该子项 `@click` 声明的回调名，按 value 路由命中视图同名 `#[callback]` |

禁用子项与面板外点击只作收起/悬停刷新，不派发事件。

## 运行时 API（global_api）

| 方法 | 说明 |
|------|------|
| `show_speed_dial_by_name(name)` | 按 `name` 显示（注册常驻 Overlay） |
| `hide_speed_dial_by_name(name)` | 按 `name` 隐藏（收起子菜单并注销 Overlay） |
| `toggle_speed_dial_by_name(name)` | 按 `name` 切换显隐 |

::: tip 优先用声明式
常规「随页面/随状态显隐」请写 `visible: {{字段}}`（§显隐控制）：按名命令式调用需要一个与组件实际可见态比对的查询入口，
而该比对在 `on_update` 里就是每帧轮询——框架的绑定重放本就能在状态跃变时代为注册/注销 Overlay，无谓的轮询与全量重绘应当避免。
:::

::: warning 注意
- 浮层组件须声明在 `Window` 根部，放进 `update_region` 插槽的 ScrollView 片段内将无法被按名命中。
- 子项为数据项自绘，不支持在 `SpeedDialItem` 内再声明子组件；子项配色可覆写：`item-bg-color`（默认底）、`item-fg-color`（默认文字）、`item-hover-bg-color`（悬停淡蓝）、`item-disabled-fg-color`（禁用灰字），单项另可用 `background-color` 覆写。未声明的属性保持内置默认值。
- 拖动 FAB 的新位置与运行期显隐**跨整树重建（resize / 最大化）保留**：框架在重建前采集 `(name, 可见态, 坐标)`、建树后按 `name` 回注并重注册浮层。**前提**是组件声明了 `name`；无名实例不参与持久化，重建后回到声明坐标与 DSL 默认显隐。
:::

## 相关组件

- [FloatLayout 悬浮窗](float_layout.md)
- [ContextMenu 右键菜单](context_menu.md)
- [MenuBar 菜单栏](menu_bar.md)
- [Button 按钮](button.md)
- [Dropdown 下拉菜单](dropdown.md)
