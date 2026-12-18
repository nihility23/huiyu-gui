# Drawer 侧滑抽屉

## 概述

抽屉（Drawer）是从窗口边缘（左 / 右 / 上 / 下）滑出的面板，常用于筛选面板、详情面板、导航菜单等需要临时占用一侧空间的交互。Drawer 与 Dialog 同属 Overlay 浮层，放在页面根（或 `Window`）下、而非 ScrollView 内，不随滚动偏移，也不参与主布局排布。

面板由**全窗半透明遮罩 + 贴边面板 + 标题栏（含 ✕ 关闭按钮）+ 自定义内容区**合成；`placement` 决定贴边轴：左 / 右抽屉占满窗口高度（宽度由 `width` 控制，缺省 30%），上 / 下抽屉占满窗口宽度（高度由 `height` 控制，缺省 30%）。

## 代码演示

### 基础用法

声明时默认隐藏（`visible: false`），由按钮回调触发显示。

```qml
Window {
    # ... 页面内容
    Drawer {
        placement: right
        width: 30%
        title: "个人信息"
        visible: false
        close-on-click-modal: true
        @close: "on_drawer_close"
    }
}
```

```rust
#[callback]
async fn open_drawer(&mut self) {
    huiyu_gui::core::common::global_api::show_drawer_by_ui_name(&self.ui_name);
}

#[callback]
async fn close_drawer(&mut self) {
    huiyu_gui::core::common::global_api::hide_drawer_by_ui_name(&self.ui_name);
}
```

完整示例见组件示例库「侧滑抽屉 Drawer」一页：页面片段 `huiyu-gui-example/assets/ui/ac/drawer.ui`，抽屉本体声明在
`huiyu-gui-example/assets/ui/ac/all_components.ui` 的 shell 根部，回调在 `huiyu-gui-example/src/view/all_components.rs`。
（Drawer 本体须放在 shell 根 / 页面根，不能放进 `content_slot` 这类会局部重建的插槽。）

## Drawer Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| placement | 滑出方向（贴边轴） | string | `left` / `right` / `top` / `bottom` | `right` |
| width | 左 / 右抽屉面板宽度（百分比基准为窗口宽） | number (px/%) | — | 30% |
| height | 上 / 下抽屉面板高度（百分比基准为窗口高） | number (px/%) | — | 30% |
| title | 标题栏文字 | string | — | — |
| content | 内容文本（无自定义子件时的纯文本展示） | string | — | — |
| visible | 是否可见 | boolean | true / false | false |
| close-on-click-modal | 点击遮罩（面板外部）是否关闭抽屉 | boolean | true / false | true |
| closable | 是否显示并启用右上角 ✕ 关闭按钮；`false` 时隐藏（遮罩关闭不受影响） | boolean | true / false | true |
| background-color | 面板背景色（支持渐变） | color | — | 主题 `dialog_bg_color` |
| border-color / border-width | 面板边框色 / 宽 | string / number | — | 主题边框 |

::: tip 与 Dialog 的差异
- 面板**贴边定位**，无 `position` 九宫格、无标题栏拖动；
- 无内置「确定 / 取消」按钮，关闭途径只有：**✕（可禁用）/ 点遮罩（可禁用）/ Esc / 编程 hide**（抽屉内子件的下拉面板开着时，`Esc` 先收面板）；
- 左 / 右抽屉的 `height` 与上 / 下抽屉的 `width` 恒为窗口全尺寸，声明无效。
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

## Drawer Events

任一关闭途径都会**同时**派发一个通用 `@click`（value 恒为 `"close"`）和语义化 `@close`：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @close | ✕ 按钮 / 点遮罩 / Esc / `hide_drawer_by_ui_name` 关闭时 | 无 value |
| @click | 上述任一关闭动作都会**额外**派发 | `event.value` = `"close"` |

```rust
#[callback]
async fn on_drawer_close(&mut self) {
    debug!("抽屉已关闭");
}
```

## 关闭路径锁定（closable / close-on-click-modal）

抽屉两条用户关闭途径各有独立开关，便于做强制阅读 / 强制填写的侧栏：

```qml
Drawer {
    placement: right
    closable: false             # 隐藏并禁用右上角 ✕（✕ 区落回面板内，不关闭）
    close-on-click-modal: false # 点遮罩不再关闭（吞掉点击，保持显示）
    @close: "on_drawer_close"
}
```

- 两个开关都关掉后，抽屉只能经编程 `hide_drawer_by_ui_name` / `visible` 绑定关闭。
- `closable` 只管 ✕；遮罩关闭由 `close-on-click-modal` 独立管，互不影响。
- 门禁测试：`default_close_paths_work`、`closable_false_blocks_close_button_click`、`close_on_click_modal_false_blocks_mask_but_x_still_closes`（drawer.rs）。

## 自定义内容（抽屉内放表单）

与 Dialog 一致，`Drawer` 支持在 DSL 中声明**子组件**作为可交互内容区。子组件由 Drawer 内部布局并持有（不进主注册表），在 Overlay 层内随面板渲染；`{{}}` 双向绑定实时回写模型。

事件派发不再走「按类型 downcast 转发」那套白名单：一次派发期间抽屉的内容子件会被**临时主表化**
（浮层宿主内容子件作用域，代码里称 **HostScope**），随后跑的就是与顶层组件**完全相同**的那条分发链——
点击 / 抬起 / 拖拽 / 移动 / 滚轮 / 按键 / 字符 / IME / 剪贴板粘贴全部覆盖，因此**所有内置组件**在抽屉里
都能真的被点亮（含自身要弹浮层面板的 `Select` / `DatePicker` 等，见下）。派发结束主表逐字复原，
子件的脏态折算为面板 Overlay 重绘；滚轮落在面板内**只滚子件**，不会把背面被遮住的 `ScrollView`/`Table` 带走。

```qml
Drawer {
    placement: right
    width: 30%
    title: "个人信息"
    visible: false
    @close: "on_drawer_close"

    VLayout {
        width: match_parent
        height: match_parent
        space: 10px
        padding: 4px
        Label    { text: "姓名：" }
        Input    { placeholder: "请输入姓名" text: {{drawer_name}} }
        Select   { placeholder: "角色" data: {{role_options}} value: {{drawer_role}} }
        DatePicker { value: {{drawer_date}} }
        CheckBox { text: "接收通知" checked: {{drawer_enabled}} }
        Button   { text: "面板内提交" @click: "on_drawer_submit" }
    }
}
```

```rust
// 内容子件的 {{}} 双向绑定会回写到模型；内部 Button 的 @click 按**子件 id** 直查路由命中本回调
//（按下落在内容子件上时事件 value 为空，旧的「value 冒泡」兜底只对
//  ✕ / 遮罩 / 面板 chrome 这类未换表的点击成立）
#[callback]
async fn on_drawer_submit(&mut self) {
    debug!("提交 name={:?} enabled={}", self.drawer_name, self.drawer_enabled);
}
```

### 支持的内容子组件

**全部组件**——白名单已作废，口径与 [`dialog.md` 「支持的内容子组件」](dialog.md#支持的内容子组件) 逐字一致：
表单型（含 `Select` / `DatePicker` / `ColorPicker` / `Cascader` / `TreeSelect` / `Upload`）、数据与导航型
（`List` / `Table` / `Tree` / `Tab` / `Pagination` / `Collapse`…）、展示型（`Label` / `Image` / `Code` / `Canvas`…）
均可直接写在抽屉里；`VLayout` / `HLayout` / `Box` 仍参与抽屉的内容堆叠布局，而 `ScrollView` / `Splitter` /
`Mask` / `MouseArea` 这类自持内容的容器按**叶子件**整体创建，其内部子件走容器自己的既有链路（两层能力叠加）。

子件自己弹浮层面板时（如 `Select` 下拉）：展开的面板叠在抽屉之上，点选项的那一次点击**不进**作用域
（面板矩形在子件矩形之外），改由既有的「Overlay 命中 → 源组件处理」链路接手——与 `ScrollView` 内部件完全同构。
面板开着时按 `Esc` 先收面板、**不会**穿透去关抽屉；抽屉关闭（✕ / 遮罩 / `hide_drawer` / `visible` 绑定置 `false`）
都会连带回收其子件留下的浮层，不留孤儿。

::: tip 内容子件交互（原「已知限制」四项已收口，与 Dialog 同口径）
- `draggable` / `drop-target`：内容子件声明后经宿主 `host_dnd_child_caps` 参与拖拽坐标命中，按 `id:` 取件走 `dnd_inner_find`。
- `@keydown` / `@keyup`：焦点在抽屉内子件时经 `focused_host_id` 进入宿主作用域派发。
- 表单校验等全局编排：深读写沿 `child_widget_entries` 递归下钻，抽屉内字段可被校验/收集。
- 窗口 resize 整树重建：内容子件运行期态（草稿、选中项）经 `runtime_state_snapshot`/`restore_runtime_state` 回注；纯 UI 焦点环不跨重建保留。
:::

::: tip 隐式容错：建树期绑定取到空串不报错
内容子件的 `{{}}` 属性绑定在**建树期**若模型字段还是空串（典型为 `String::new()` 初值），框架会把空串
原样下发给组件，不解析报错、不 panic：`total: {{msg_total}}` / `current: {{msg_page}}` 会被
`Pagination` 静默按 0 条 / 1 页处理。这正是「先建浮层、后查接口灌数据」时序能跑起来的前提；
若日后把空串收紧为解析报错，必须同时给业务留出显式初值口径（`documents/binding_expression.md`）。
:::

门禁测试（`widget_trait::host_scope_content_tests`、`drawer.rs`）：
`drawer_child_button_click_goes_through_generic_chain`、`drawer_child_select_opens_panel_commits_and_releases`、
`wheel_inside_drawer_scrolls_only_child_list`、`typing_goes_into_drawer_child_input`、
`hide_drawer_purges_child_dropdown`、`binding_style_close_is_self_healed_on_next_press`。

上述只断言「事件发出来了」；「有没有人接」由工厂级路由门禁
`widget_factory::overlay_child_click_route_tests`（`drawer_child_click_is_routed` /
`tab_page_child_click_is_routed` / `tab_template_child_click_is_routed`）钉住：建树登记完成后
以**子件 id、value 留空**真派发一次，`DispatchOutcome::Miss` 即红。

## 集合与选项绑定的穿透

抽屉里的子件写 `data: {{rows}}`、`options: {{opts}}`、`nodes: {{tree}}`、`model: {{items}}` 这类
**集合 / 选项绑定**，与标量 `{{}}` 一样能实时回灌到子件上（改造前不行，见下）。

改造前的断点不在登记侧——`register_dialog_inner_bindings` 一直会把子件的 `data:` / `options:`
收进绑定表——而在**回灌出口**：每个 setter 手写一份宿主 downcast 白名单，且清单互不一致。

| 回灌口 | 改造前覆盖的宿主 | 漏掉的 |
|--------|------------------|--------|
| `set_list_data_any` / Tree / Table / Cascader / TreeSelect | Tab、ScrollView、Splitter | **Dialog / Drawer / FloatLayout** |
| `set_select_options` | ScrollView、Dialog、Drawer、FloatLayout、Splitter | **Tab** |
| `set_repeater_data` | 仅顶层主注册表 | 一切容器 |

标量绑定走的是另一条出口（`set_widget_attr` → 宿主 `set_inner_widget_attr`，早已穿透），
因此现象是「**同一个子件上 `text:` 生效、`data:` 静默失效**」，极易被误判成字段名写错。

现在所有数据 / 选项 setter 统一收到一条**数值 component id 寻址**上：

1. `Widget::inner_widget_by_numeric_id(id)`——宿主自述钩子，默认实现为「在 `child_widget_entries()`
   里按 id 找」，故**任何容器只要覆写了 `child_widget_entries`，就自动被集合回灌覆盖**，无需再登记类型
   （与 运行期态递归同一哲学）；
2. `TabControl` 覆写该钩子为自身的 `find_widget_by_id`——因为它的 `child_widget_entries` 按**页序**交出，
   同模板多页（`TabTemplate` + 动态页）各页子件**共享同一 component id**，线性查会命中页序首位的
   **隐藏页**，可见页仍空白；
3. 上两趟都没命中时，`WidgetRegistry::find_widget_deep` 沿 `child_widget_entries` 做迭代 DFS 兜底，
   覆盖「宿主的宿主」（抽屉里套 `ScrollView` 再放 `List`）等任意深度嵌套。

命中后一律置 `needs_full_render`：内部子件不在脏区体系内，只标脏区画不出来。
**类型不符不算成功**——id 命中的是 `Label` 而回灌的是行数据时返回 `false`，
让上层绑定统计如实反映「没推下去」，同时不顺手标脏（否则每帧退化成整屏重合成）。

::: warning 口径订正
曾有方案提议「改走 `inner_dsl_entries()`」。那是 **DSL 字符串 id** 的通道
（`with_widget_by_id("abc")` 用，见下节）；`data:` / `options:` 绑定在运行期持有的是
**数值 component id**，对应的下钻口是 `child_widget_entries()` 与上面的新钩子。两者不要混用。
:::

门禁测试（`widget_trait::inner_data_host_tests`）：
`drawer_inner_list_receives_collection_data`（主缺口：抽屉内 `List` 收行数据）、
`tab_page_select_receives_options`（互补缺口：页内 `Select` 收选项）、
`tab_current_page_wins_for_shared_template_id`（同模板多页只灌可见页）、
`nested_host_owned_child_receives_collection_data`（自定义容器仅覆写 `child_widget_entries` 即被覆盖）、
`dialog_repeater_receives_data_and_type_mismatch_is_false`（`Repeater` 补漏 + 类型不符报 false 且不标脏）。

## 内容子件按 id 寻址

抽屉内容子组件不进主注册表，但**只要写了 `id:`，就能被 `global_api::with_widget_by_id`
命中** —— 内容子在构建时把模板的 `id:` 记进 `Widget::inner_dsl_entries` 明细交出
（不要求子件覆写 `Widget::dsl_id`），嵌套容器逐层递归覆盖。命中后走整帧重绘；
内容重建后旧 `id` 立即失效。

## 模态焦点域

Drawer 打开时，键盘焦点被**封闭**在其作用域内：`Tab`/`Shift-Tab` 只在抽屉内可聚焦件循环、出不去；
关闭后焦点**归还**给打开前的焦点件（嵌套由模态栈逐层处理）。内容子件的可聚焦 id 经
`Widget::focusable_inner_ids` 钩子纳入作用域。见 [键盘焦点导航 focus_navigation](focus_navigation.md)。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Dialog 对话框](dialog.md)
- [Popup 弹出面板](popup.md)
- [Button 按钮](button.md)
- [List 列表——浮层里的 List / GridView 抬起提交见 list.md 同名节](list.md)
