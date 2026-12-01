# SwipeLayout 滑动操作容器

## 概述

滑动操作容器（SwipeLayout）是**列表行滑动揭示动作**组件：纵向排布若干内容行，按住某行**横向拖动**（跟手 + 方向锁定）从对侧揭示操作按钮区，松手自动回弹吸附；点击动作项派发回调并收起。同一时刻**仅一行**保持展开。等效于移动端 ToDo 列表左滑删除的交互。

## 代码演示

```qml
VLayout {
    Label { text: "待办事项（向左拖动行）" font-size: 15px font-weight: bold }

    SwipeLayout {
        width: 560px
        item-height: 48px
        action-width: 140px

        # 内容行：Label 子件逐条成为可滑动的行
        Label { text: "完成发布计划评审" }
        Label { text: "整理接口文档" }
        Label { text: "修复列表分页缺陷" }

        # Button 子件 = 行尾动作区按钮，@click 声明回调名
        Button { text: "删除" @click: "on_swipe_delete" }
    }
}
```

```rust
// 动作项点击：event.value = Button 声明的 @click 回调名，
// event 同时携带 item_index（行序号）与行文本，供回调内区分操作哪一行
#[callback]
async fn on_swipe_delete(&mut self, event: &Event) {
    let row = event.item_index.unwrap_or(0);
    self.status = format!("删除第 {} 行", row + 1);
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/swipe_layout.ui`（启动中心「滑动操作 SwipeLayout」分类页：5 条任务行 + 1 个「删除」动作）。

## SwipeLayout Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| item-height | 每个内容行的行高 | number (px) | — | 50 |
| action-width | 揭示出的动作区宽度（拖拽跟手 clamp 上限） | number (px) | — | 120 |
| width / height | 容器尺寸（高度缺省按 `行数 × item-height` 自适应） | number (px) | — | — |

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

## 子节点

| 子节点 | 角色 | 说明 |
|--------|------|------|
| `Label { text }` | 内容行 | 按声明顺序逐条成为可滑动的行 |
| `Button { text @click }` | 行尾动作项 | `text` 为按钮显示字，`@click` 为点击派发的回调名 |

## 交互行为

| 交互 | 行为 |
|------|------|
| 按住行横向拖动 | 方向锁定（水平位移 > 8px 且 > 垂直位移 × 1.5 才进入拖拽），内容行跟手平移，最大 `action-width` |
| 松手 | 200ms 回弹吸附：拖过动作区一半则保持展开，否则回弹收起 |
| 点击动作按钮 | 派发 `@click` 回调并收起该行 |
| 点击已展开行 / 其他行 / 容器外 | 收起当前展开行（点其他行时该行进入新的拖拽） |

## SwipeLayout Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击揭示出的动作按钮 | 经宿主冒泡派发：`event.value` = 动作 `Button` 声明的回调名，`event.item_index` = 行序号，item 文本 = 该行内容 |

内容行（Label）本身不派发事件；仅动作按钮触发 @click。

::: warning 注意
- **`background-color` 在 DSL 中不生效**：`create_widget` 未读取该属性（示例 .ui 中的声明会被忽略），行/动作区配色为内置硬编码。
- 仅支持**尾部动作**（左滑揭示右侧按钮区）：数据结构预留了 leading_actions（右滑揭示左侧动作），但 DSL 尚无配置入口。
- 拖拽、展开状态为运行期瞬态：整树重建（切页 / resize）后回到初始收起态。
- 位于 ScrollView 内容区内时事件分发已适配，可正常滚动容器内滑动。
:::

## 相关组件

- [List 列表](list.md)
- [ScrollView 滚动容器](scrollview.md)
- [Button 按钮](button.md)
- [MouseArea 鼠标区域](mouse_area.md)
