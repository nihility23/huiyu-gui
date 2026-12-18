# Dialog 对话框

## 概述

对话框（Dialog）是在保留当前视图的情况下打开一个模态窗口，常用于确认、提示或表单录入。Dialog 属于 Overlay 浮层，放在 `Window` 下（而非 ScrollView 内），不随滚动偏移。

## 代码演示

### 基础用法

声明时默认隐藏（`visible: false`），由按钮回调触发显示。

```qml
Window {
    # ... 页面内容
    Dialog {
        x: 300
        y: 200
        width: 360
        height: 240
        title: "Dialog Title"
        content: "This is a modal dialog with all components demo."
        modal: true
        visible: false
    }
}
```

```rust
#[callback]
async fn show_dialog(&mut self) {
    huiyu_gui_core::common::global_api::show_dialog_by_ui_name(&self.ui_name);
}
```

::: tip 提示
上述 `show_dialog_by_ui_name` 按当前视图的 `.ui` 文件定位其中声明的 Dialog。若视图中声明了多个 Dialog，配合 `visible` 属性的运行期更新（`set_widget_attr(widget_id, "visible", "true")`）控制具体弹窗。
:::

## 按名称打开 / 关闭

给 `Dialog` 写 `name:` 后，可用**按名**的开关 API 精确控制某个对话框（区别于会忽略名称、只命中第一个 Dialog 的 `*_by_ui_name`）。这与 `Popup` / `FloatLayout` / `SpeedDial` 的按名口径一致：

```qml
Dialog {
    name: "user_editor"
    title: "新增用户"
    # ...
}
```

```rust
// 打开：注册 Overlay 并显示同名 Dialog
huiyu_gui_core::common::global_api::show_dialog_by_name("user_editor");
// 关闭：注销 Overlay 并隐藏
huiyu_gui_core::common::global_api::hide_dialog_by_name("user_editor");
// 切换：当前可见则隐藏，反之显示
huiyu_gui_core::common::global_api::toggle_dialog_by_name("user_editor");
```

| 全局 API | 作用 |
|----------|------|
| `show_dialog_by_name(name)` | 打开 `name` 匹配的 Dialog |
| `hide_dialog_by_name(name)` | 关闭 `name` 匹配的 Dialog |
| `toggle_dialog_by_name(name)` | 切换 `name` 匹配的 Dialog 显隐 |

底层链路：`WidgetRegistry::find_dialog_id_by_name(name)` 逐个比对 `Dialog.name` 命中 widget id，再转 `show_dialog` / `hide_dialog` / `toggle_dialog`（后者读 `is_visible` 决定方向）。门禁测试：`create_widget_reads_dialog_name`、`find_dialog_by_name_show_hide_toggle`（widget_trait.rs）。

## 弹出位置（position / offset-x / offset-y）

浮层的落位由**布局引擎单一权威** `huiyu-gui-ui/src/tree/locate.rs` 的浮层分支计算（`compute_floating_pos`），
`Dialog` / `Popup` / `SpeedDial` / `ContextMenu` / `FloatLayout` 等共用同一份词表与同一套算式，组件侧不再各写一份。

### 默认值：不写 x/y 就是居中（Drawer 除外）

除 `Drawer` 外的独立对话框 / 弹出框（`Dialog`、`Popup`、`FileDialog`、`MessageBox`、
`ProgressDialog`、`AnimalDialog`、`FloatLayout`）**未声明 `position` 且未声明 `x`/`y`** 时，
统一默认按 `center` 在**本视图内容区**居中弹出。业务不必再手算 `x: (窗宽 - 弹窗宽) / 2`：

```qml
Dialog {
    width: 40%
    height: 46%
    title: "新增用户"
    # 不写 x/y、不写 position ⇒ 自动居中
}
```

`SpeedDial` 的缺省档是 `bottom-right`（典型 FAB 锚定位）；`ContextMenu` 要贴光标，
下拉 / 选择器 / `Tooltip` 要贴触发控件，均沿用各自的锚点坐标。`Drawer` 是唯一的居中例外：
按 `placement`（left / right / top / bottom，缺省 right）贴边并占满该轴，
**不读** `position` / `x` / `y`。

四个专用对话框（`FileDialog` / `MessageBox` / `ProgressDialog` / `AnimalDialog`）与
`FloatLayout` 的 Overlay 绘制统一读布局层算定的自有坐标，所以显式 `x`/`y`、`position`、
`offset-x`/`offset-y` 对它们同样生效；不写坐标时由布局层给居中。

### 常驻导航条让出的空间由框架承担

视图带常驻层（`layer-dock` / `layer-strip`，例如顶部 50px 导航条）时，内容区已被内缩：
`WidgetFactory::build_view_content_with_persistent_inset` 先按内缩后的可用区 `(aw, ah)` 跑布局，
再对整棵布局树做一次纯平移 `(dx, dy)`。因此：

- **居中基准是内缩后的内容区**，弹窗天然避开导航条，`+50` 这类补偿**不需要业务手写**；
- 反过来，DSL 里显式写的 `x`/`y` 是**内缩前**的坐标，框架仍会再叠加 `(dx, dy)`。
  手写 `y: 423.5 - height / 2` 这种「按整窗算的居中」在带常驻层的视图里会整体偏下 50px ——
  这正是应该改用 `position: center`（或干脆不写坐标）的原因。

### position 词表

大小写与下划线不敏感（`BOTTOM_RIGHT`、`center_left` 均可），裸标识符与引号写法等价。

| 取值 | 含义 | 算式（pw/ph = 内容区宽高，w/h = 浮层宽高） |
|------|------|------|
| `center` | 双轴居中（除 Drawer 外所有独立浮层缺省） | x = 0.5·(pw−w)，y = 0.5·(ph−h) |
| `top` / `top-center` | 贴顶 + 水平居中 | x = 0.5·(pw−w)，y = 0 |
| `bottom` / `bottom-center` | 贴底 + 水平居中 | x = 0.5·(pw−w)，y = ph−h |
| `left` / `center-left` | 贴左 + 垂直居中 | x = 0，y = 0.5·(ph−h) |
| `right` / `center-right` | 贴右 + 垂直居中 | x = pw−w，y = 0.5·(ph−h) |
| `top-left` / `top-right` | 贴顶 + 贴左 / 贴右 | 对应分数 0 / 1 |
| `bottom-left` / `bottom-right` | 贴底 + 贴左 / 贴右（SpeedDial 缺省） | 对应分数 0 / 1 |
| `custom`（别名 `manual`） | **我自己摆**：完全不走九宫格，改读 `x`/`y`（未写则 0） | x = DSL x，y = DSL y |

结果统一 `.max(0.0)` 钳到非负（浮层比内容区还大时贴左上，不出现负坐标）。

::: warning 优先级
**写了 `position`（非 custom）就覆盖显式 `x`/`y`**。想精确摆放请用 `position: custom` + `x`/`y`，
或者干脆不写 `position` 只写 `x`/`y`（隐式 custom，二者等价）。
旧版本把 `custom` 当未识别值处理，会出现「明明写了坐标却被居中」，现已修正。
:::

非法取值（如拼错成 `cenetr`）会**告警一次**并按 `center` 回落 —— 回落行为与旧版逐字一致，
只是多了一条诊断，日志里能直接看到合法词表。**去重键是 `position` 的 DSL 字面量**（不含组件 id / 视图名）：
同一个非法词**全进程只报一次**，跨视图、跨整树重建、跨窗口 resize 都不再刷屏；
换一个不同的非法词则会再报一条。（注：窗级模态的「无法开窗」告警是另一张表，按 `ui_name` 去重，见 [Application §3.1](application.md)。）

### offset-x / offset-y：落位后的微调

两个偏移在**任一**落位路径（九宫格 / 缺省居中 / custom）算出坐标**之后**统一叠加，
只平移原点、不改尺寸；未声明 ⇒ 0 ⇒ 逐像素等于不写。口径与 [Badge](badge.md) 的同名属性一致。

```qml
Dialog {
    width: 420
    height: 300
    position: center
    offset-y: -20      # 居中基础上再上提 20px（视觉重心偏上）
}

Dialog {
    position: top
    offset-y: 8        # 贴顶再留 8px 呼吸位
}

Dialog {
    position: custom
    x: 100
    y: 200
    offset-x: 5        # ⇒ 实际 (105, 200)
}
```

### 尺寸与百分比

`width` / `height` 支持百分比（`width: 40%` 按内容区宽换算）与 px/dp/pt；
**未声明时缺省 200×150**，所以「只写 position 不写尺寸」的弹窗会是个小框，请一并声明尺寸。

门禁测试（`huiyu-gui-ui` · `tree::locate`）：`floating_percent_size_and_center_position`、
`floating_position_vocabulary_single_axis_and_custom`、`floating_offset_shifts_origin_only`。

> 真机走查（Windows 桌面 · 200% DPI）：`scripts/verify_floating_position.ps1`（历史脚本，当前仓未含）+ 演示页 `ac/floating_position`，
> **28 项全绿**：八个浮层（单轴词 / custom / offset / 非法词 / SpeedDial 缺省）在 1080×720 与 967×604
> 两档内容区下逐像素符合上表算式（位置容差 1.5px / 尺寸 0.5px）；custom 两档坐标不动、offset 只移原点、
> 非法词告警全程 1 条、`hide()` 后落位保持。**尚未实测**：常驻导航层 +50 内缩与 DSL 显式坐标的叠合观感
> （演示页未挂 rail）。读数见 [RoadmapFinished · 真机端到端走查读数](../../docs/roadmap/RoadmapFinished.md)。

## 模态的两个层级：页内 Dialog vs 顶层窗

`Dialog { modal: true }` 拦的是**本视图内**的底层交互（遮罩 + 命中拦截）； 起另有一层
**窗级模态**：新开一个 `Window` 根视图并拦住**发起窗口**的输入。两者不互相替代，按「框要不要独立成窗」选：

| 维度 | 页内 `Dialog { modal: true }` | 顶层窗 `Window { modal: true }` / `open_modal_view` |
|------|------|------|
| 载体 | 当前视图的 Overlay 浮层，不新建窗 | 独立顶层窗口（桌面/iOS 真窗，Web 新标签页） |
| 拦截范围 | 本视图底层组件（遮罩区） | **父窗整窗**的鼠标/键盘/滚轮/IME；其它独立窗不受影响 |
| 平台可用性 | 四端一致（Android / Web 同样成立） | 仅多窗口平台；Android 单窗口 / Web 新标签页 / 原地导航 ⇒ 告警一次并忽略 |
| 尺寸与坐标 | 自己声明 `width`/`height`/`position`，受内容区与常驻层内缩影响 | 就是一个窗，尺寸由 `Window` 的 `width`/`height` 定，**无需手算居中坐标** |
| 结果回传 | `@confirm` / `@cancel` / `@close` + `@click`（`event.value` = 动作名） | 父视图 `on_modal_result`：`event.text()` = 结果串、`event.item_data` = 子视图 `ui_name` |
| 多页复用 | 每个宿主页都得内联一份（或 `Include` 片段 + 共享回调） | 一份 `.ui` 全局复用，哪个页发起就挡哪个页 |

选型建议：**确认/提示/短表单用页内 `Dialog`**（四端一致、无平台退化）；
**多页共用的复杂编辑器、需要独立窗口尺寸/任务栏图标的框用窗级模态**。
窗级模态的完整口径（`owner` 指名父视图、`open_modal_view_from`、`close_modal_view_with_result`、
拦截边界与告警）见 [Application §3.1 窗级模态](application.md)。

## Dialog Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| x / y | 弹窗绝对坐标（**内缩前**坐标，见「弹出位置」）；写了即视为 custom，除非同时写了非 custom 的 `position` | number (px) | — | 不写则按 `position` 落位 |
| width / height | 弹窗尺寸，支持百分比 | number (px / %) | — | 200 / 150 |
| position | 落位档位（见「弹出位置」词表） | string | center / top / bottom / left / right / custom / 九宫格组合词 | Dialog 缺省 center（未写 x/y 时） |
| offset-x / offset-y | 落位后的原点微调，只平移不改尺寸 | number (px) | — | 0 |
| name | 组件名称标识（供按名显隐，见下文「按名称打开 / 关闭」） | string | — | "" |
| title | 标题栏文字 | string | — | — |
| content | 内容文本 | string | — | — |
| modal | 是否模态（阻塞**本视图**底层交互；要拦住整个父窗请用窗级模态，见上文） | boolean | true / false | true |
| visible | 是否可见 | boolean | true / false | false |
| show-buttons | 是否显示内置「确定/取消」按钮；`false` 时内容区铺满（做成全自定义） | boolean | true / false | true |
| closable | 是否显示并启用右上角 × 关闭按钮；`false` 时隐藏（遮罩 / 内置按钮关闭不受影响） | boolean | true / false | true |
| mask-closable | 点击遮罩（对话框外部）是否关闭；`false` 时只能走 × / 内置按钮关闭。关闭判定与画面同源：点落在**画出来的**面板内绝不算遮罩点击（见下文「关闭路径锁定」） | boolean | true / false | true |
| confirm-text | 内置「确定」按钮文案（见下文「内置按钮」） | string | — | 确定 |
| cancel-text | 内置「取消」按钮文案 | string | — | 取消 |
| button-width | 内置按钮宽度，两颗同宽；面板过窄时自动收缩 | number (px) | ≥ 40 | 70 |
| button-font-size | 内置按钮字号（文字在槽内的居中按此值排版） | number (px) | ≥ 6 | 14 |
| confirm-color | 「确定」底色，纯色或 `linear-gradient(...)` | color | — | 主题 `primary_color` |
| cancel-color | 「取消」底色，纯色或 `linear-gradient(...)` | color | — | 主题 `button_bg_normal` |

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

## Dialog Events

`Dialog` 在关闭时**同时**派发一个通用 `@click`（携带结果字符串）和一个语义化事件 `@confirm` / `@cancel` / `@close`（对照源码 `WidgetRegistry`）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @confirm | 点击**确认**按钮关闭时 | 无 value |
| @cancel | 点击**取消**按钮关闭时 | 无 value |
| @close | 点击**关闭(X)按钮**或点击模态蒙版关闭时 | 无 value |
| @click | 上述任一关闭动作都会**额外**派发 | `event.value` = `"confirm"` / `"cancel"` / `"close"` |

```qml
Dialog {
    title: "提示"
    content: "确认删除？"
    visible: {{show}}
    @confirm: "on_dialog_confirm"
    @cancel:  "on_dialog_cancel"
    @close:   "on_dialog_close"
}
```

```rust
// 语义化事件：分别在确认 / 取消 / 关闭时触发，无需判断 value
#[callback]
async fn on_dialog_confirm(&mut self) {
    info!("用户点击确认");
    // ... 执行确认逻辑，并关闭弹窗
}

#[callback]
async fn on_dialog_cancel(&mut self) {
    info!("用户点击取消");
}

#[callback]
async fn on_dialog_close(&mut self) {
    info!("用户关闭弹窗");
}
```

::: tip
- `@confirm` / `@cancel` / `@close` 三者互斥，一次关闭只会触发其中之一；它们与 `@click` **同时**派发，可按需选用（用 `@click` + `value` 一个回调处理，或用三个语义化回调分别处理）。`@close` 的 `value` 为关闭来源（`"x"` / `"mask"` / `"escape"` / `"program"`，见上文「关闭路径锁定」）。
- 关闭后如使用 `visible` 双向绑定，需在回调里把绑定的 `show` 字段置为 `false` 以同步模型状态。
- `visible: {{…}}` 绑定是**真口径**：值为 true 时框架自动注册 Overlay、false 时注销（2026-11-24 起，`set_widget_attr` 的 visible 拦截臂已泛化到全部浮层宿主——Dialog/Drawer/FloatLayout/SpeedDial/Popup/Dropdown/ContextMenu 同一行为）。整树重建（resize/最大化/热重载）也不会丢正在显示的弹框：框架在重建前抓取各浮层宿主的运行期显隐与坐标、重建后统一回注重注册。
:::

## 关闭路径锁定（closable / mask-closable）

Dialog 有三条用户关闭途径：右上角 ×、内置「确定/取消」按钮、点遮罩（模态/非模态都点外关）。两个开关分别锁住「×」与「点遮罩」，便于做强制确认类弹窗：

```qml
Dialog {
    title: "操作确认"
    closable: false       # 隐藏并禁用右上角 ×（禁用时 × 区域放行给标题栏拖拽）
    mask-closable: false  # 点遮罩不再关闭（吞掉点击，保持显示）
    show-buttons: true    # 只留「确定/取消」按钮这条关闭途径
    @confirm: "on_force_confirm"
}
```

- `closable: false` 只隐藏 ×：内置按钮与点遮罩仍可关闭；配合 `show-buttons: false` + `mask-closable: false` 可做成**只能由程序关闭**的弹窗（显隐走 `visible` 绑定 / `set_widget_attr`）。
- `mask-closable: false` 不影响 × 与内置按钮：模态与非模态的点外关闭统一由它管（命名对齐 Drawer 的 `close-on-click-modal`，`modal` 本身是渲染语义不做关闭开关）。
- **关闭判定与画面同源**：遮罩判据要求点击落在**绘制侧面板矩形**（Overlay 建帧快照）**与** live 几何**两份矩形之外**才触发——面板几何因 `set_position`/`set_size` 与画面分叉时，「点在画出来的面板内」不再被误判成点遮罩而整框消失（宁可不关不误关，误关丢的是半张表单）。真按遮罩关闭时框架会打一条 `warn!` 日志（含点击坐标与两份面板矩形），「框自己没了」这类报障可直接对账。
- **关闭来源可诊断**：`@close` 事件的 `value` 即关闭来源——`"x"`（右上角 ×）/ `"mask"`（点遮罩）/ `"escape"`（Esc 键）/ `"program"`（程序侧 `hide()` 或 `visible` 绑定置 false）。业务可在 `@close` 里按来源分流，例如遮罩关闭先弹「未保存确认」而不是直接丢输入。`@click` 的 value 仍是结果串（`"confirm"` / `"cancel"` / `"close"`），不受影响。
- 门禁测试：`default_close_paths_work`、`closable_false_blocks_close_button_click`、`mask_closable_false_blocks_outside_click_but_x_still_closes`、`mask_click_inside_drawn_panel_never_closes_after_geometry_fork`、`close_reason_reflects_the_actual_close_path`、`mask_outside_still_closes_without_a_registered_overlay_frame`、`set_position_repositions_content_children`（dialog.rs）。

## 内置「确定 / 取消」按钮的摆位与覆写

`show-buttons: true` 时那两颗按钮是**框架自绘的窗体装饰**，不是 `Button` 子件：它们画在
`create_overlay_entry` 的 Overlay 绘制闭包里，因此既不占 DSL 子节点、也不能挂 `@click`
（点击由 Dialog 的命中测试折算成 `confirm` / `cancel` 动作，见上文「Dialog Events」）。

### 摆位：槽位几何 + 量宽居中

两颗按钮**同宽同高**，横向从面板右缘往左排（`右缘留白 10 / 按钮间距 10 / 底部留白 15`），
纵向落在面板底部按钮带内；面板过窄时按钮**自动收缩**而不是溢出左缘：

```
可放宽度 fit   = (面板宽 − 10 − 10) / 2
实际宽度 bw    = clamp(button-width, 40, fit)      # 缺省 70
取消按钮左缘   = x + 面板宽 − bw − 10
确定按钮左缘   = 取消按钮左缘 − bw − 10
按钮顶缘 by    = y + 面板高 − 30 − 15
```

文字起点过去是字面量 `box_x + 10`（即「确定」两颗全偏左）。现改为**按量宽居中**：

```
text_x = box_x + (bw − render.get_text_width(文案, 字号)) / 2
```

以缺省档（`bw = 70`、字号 14）算，「确定」约 28px 宽 ⇒ 起点 `+21`，比旧值右移 11px，
视觉上才真正落在按钮中间。文字纵向同理取 `box_y + (30 − 字号) / 2`（缺省 ⇒ `+8`，
比旧的字面量 `+7` 下移 1px，这 1px 是本批唯一的观感变化）。

**量宽失败即回落旧算式**（`box_x + 10`）：测量结果非有限数、`≤ 0`（无头 / 桩渲染器、
字体后端未就绪）或**超出按钮宽度**（长文案塞不进）三种情况都走兜底 —— 宁回旧观感，
也不画出压出右缘的文字。`button-font-size` / `button-width` 都参与居中计算，改字号不会让居中失准。

### 声明式覆写

```qml
Dialog {
    title: "删除确认"
    width: 420
    height: 260
    show-buttons: true
    confirm-text: "删除"        # 缺省「确定」
    cancel-text: "关闭"         # 缺省「取消」
    button-width: 96px          # 两颗同宽，缺省 70
    button-font-size: 15px      # 缺省 14
    confirm-color: #f56c6c      # 缺省主题 primary_color
    cancel-color: "linear-gradient(180deg, #fafafa 0%, #ebeef5 100%)"
    @confirm: "on_delete"
}
```

颜色走 [Button](button.md) 同一套 `linear-gradient(...)` 解析（`gradient_util::resolve_paint`），
非法串回落主题色；不声明的那颗仍取主题（`confirm` → `primary_color`、`cancel` → `button_bg_normal`），
不会被另一颗的自定义值带偏。

> **高度与间距没开口**：按钮高 30 与底部留白 15 共同锚在 Dialog 固定的 50px 按钮带上，
> 单独开放 `button-height` 会与那条带打架（要么压住内容区、要么悬空）。确有这种需求的，
> 按既有口径关掉内置按钮自绘底栏：`show-buttons: false` + 在内容子件里放自己的 `Button`。

::: warning 生效时机（Overlay 是建帧快照）
- 这六个值是在 `create_overlay_entry` 里**按值捕获**进 Overlay 绘制闭包的，重录只发生在
  ① `show_dialog` / `show_dialog_by_name`（每次显示）② 整树重建且 Dialog 当时可见
  （resize、`update_region`、`navigate_to_view`）。
- 故**运行期** `set_widget_attr(id, "confirm-text", …)` 改这些字段，要等**下一次 show** 才见像素；
  想立即改观感，就 `hide_dialog_by_name` + `show_dialog_by_name` 走一次重录。
- 命中区域不受此影响：`handle_mouse_click` 每次实读组件字段，因此不存在「看不见却点得到」，
  也不会出现「新热区配旧像素」。写进代码注释是为了防止后来者把它当即时属性调。
:::

门禁测试：dialog.rs 的 `default_button_slots_match_the_legacy_literals_bitwise`（缺省槽位逐位
等于改造前字面量）、`hit_area_follows_the_declared_button_width`、`text_start_is_centered_by_measurement`、
`text_falls_back_to_legacy_pad_when_measurement_is_unusable`、`text_is_vertically_centered_in_the_slot`、
`narrow_panel_shrinks_the_buttons_instead_of_spilling_left`、`set_attr_routes_the_button_channel_without_shadowing_geometry`；
widget_trait.rs 的 `factory_leg_reads_the_dialog_button_channel`（工厂臂）、
`example_dialog_page_configures_builtin_buttons_through_the_factory`（演示页第五处同步）。

## 自定义内容（对话框内放表单）

除纯文本 `content` 外，`Dialog` 支持在 DSL 中声明**子组件**作为可交互内容区（如对话框内嵌表单）。子组件由 Dialog 内部布局并持有，在 Overlay 层内随面板渲染。

事件派发不再走「按类型 downcast 转发」那套白名单：一次派发期间 Dialog 的内容子件会被**临时主表化**
（浮层宿主内容子件作用域，代码里称 **HostScope**），随后跑的就是与顶层组件**完全相同**的那条分发链——
点击 / 抬起 / 拖拽 / 移动 / 滚轮 / 按键 / 字符 / IME / 剪贴板粘贴全部覆盖，因此**所有内置组件**在对话框里
都能真的被点亮（含自身要弹浮层面板的 `Select` / `DatePicker` 等，见下）。派发结束主表逐字复原，
子件的脏态折算为面板 Overlay 重绘。

### 用法

在 `Dialog { }` 内声明一个容器（单子容器直接采用，多个子节点隐式按竖向堆叠排布），容器内放交互子件：

```qml
Dialog {
    title: "新增用户"
    width: 40%
    height: 46%
    modal: true
    visible: {{dlg_visible}}
    show-buttons: true
    @confirm: "on_dialog_confirm"
    @cancel:  "on_dialog_cancel"
    VLayout {
        width: match_parent
        height: match_parent
        space: 10px
        padding: 4px
        Label    { text: "姓名：" }
        Input    { placeholder: "请输入姓名" text: {{dlg_name}} }
        Select   { placeholder: "角色" data: {{role_options}} value: {{dlg_role}} }
        DatePicker { value: {{dlg_date}} }
        CheckBox { text: "启用" checked: {{dlg_enabled}} }
        Button   { text: "内部提交" @click: "on_dlg_inner_submit" }
    }
}
```

```rust
// 内容子件的 {{}} 双向绑定会回写到模型；内部 Button 的 @click 走事件 value 冒泡命中本回调
#[callback]
async fn on_dlg_inner_submit(&mut self) {
    info!("提交 name={:?} enabled={}", self.dlg_name, self.dlg_enabled);
}
```

### 支持的内容子组件

**全部组件**——旧白名单（只认 `Input`/`TextArea`/`Button`/`CheckBox`/`Switch`/`Radio`/`Slider`）已作废：

- 表单型：`Input`、`TextArea`、`Button`、`CheckBox`、`Switch`、`Radio`、`Slider`、`Select`、`DatePicker`、`ColorPicker`、`Cascader`、`TreeSelect`、`Upload`、`Link`、`FormItem`
- 数据 / 导航型：`List`、`Table`、`Tree`、`Tab`、`Repeater`、`Pagination`、`Steps`、`Breadcrumb`、`MenuBar`、`ToolBar`、`Carousel`、`Collapse`、`Calendar`
- 展示型：`Label`、`Image`、`Divider`、`Badge`、`QrCode`、`Barcode`、`Progress`、`Code`、`RichEditor`、`Canvas`、`Surface`、`Html`、`Video`、`Audio`
- 容器型：`VLayout`、`HLayout`、`Box`（复用竖 / 横堆叠布局）；`ScrollView`、`Splitter`、`Mask`、`MouseArea` 等自持内容的容器按**叶子件**整体创建，其内部子件走该容器自己的既有链路（两层能力叠加，互不干扰）

### 事件与数据绑定

| 内容子件 | 事件 | 派发方式 |
|----------|------|----------|
| Button | `@click` | 与顶层按钮同语义：按下即以**子件 `component.id`** 派发 |
| CheckBox / Switch / Radio / Slider / Select / DatePicker / … | `@change` | 按子件 `component.id` 注册回调（走通用链，不再是宿主冒泡） |
| Input / TextArea | `@input` | 按子件 `component.id` 注册回调 |
| `{{}}` 绑定 | text / checked 等 | 与主注册表内组件一致：模型→视图经 `set_widget_attr` 下钻写入；视图→模型经输入绑定回写 |

子件自身要弹浮层面板的组件（`Select` 下拉、`DatePicker` 日历、`ColorPicker` 调色板、`Cascader` 级联、
`TreeSelect` 树选择、`Pagination` 每页条数…）在面板里**照常弹出与收起**：展开时该面板自己是一层 Overlay，
叠在对话框之上；下一次点击落在面板上时**不进**作用域（面板矩形在子件矩形之外），改由既有的
「Overlay 命中 → 源组件处理」链路接手——与 `ScrollView` 内部件完全同构。关闭对话框（`hide_dialog`、
✕、遮罩、`Esc`）或经 `visible: {{字段}}` 绑定直接置 `false`，都会连带回收其子件留下的浮层，不留孤儿。

::: tip 内容子件交互（原「已知限制」四项已收口）
- `draggable` / `drop-target`：内容子件声明后经宿主 `host_dnd_child_caps` 报给拖拽总线，与顶层件同等参与坐标命中；按 `id:` 取件走宿主 `dnd_inner_find`。
- `@keydown` / `@keyup`：焦点在对话框内子件时经 `focused_host_id` 进入宿主作用域派发，焦点在主表件时仍归顶层。
- 表单校验等全局编排：深读写沿 `child_widget_entries` 递归下钻，内容子件的 `register_form_item` 字段可被校验/收集；`id:` 寻址仍可用。
- 窗口 resize 整树重建：内容子件的运行期态（文本框草稿、选中项等）经 `runtime_state_snapshot`/`restore_runtime_state` 采集回注；纯 UI 焦点环不跨重建保留。
:::

门禁测试（`widget_trait::host_scope_content_tests`）：`dialog_child_button_click_goes_through_generic_chain`、
`drawer_child_select_opens_panel_commits_and_releases`、`wheel_inside_drawer_scrolls_only_child_list`、
`typing_goes_into_drawer_child_input`、`hide_drawer_purges_child_dropdown`、`binding_style_close_is_self_healed_on_next_press`。

## 内容子件按 id 寻址

对话框内容子组件不进主注册表，但**只要写了 `id:`，就能被 `global_api::with_widget_by_id`
命中** —— 内容子在构建时把模板的 `id:` 记进 `Widget::inner_dsl_entries` 明细交出
（不要求子件覆写 `Widget::dsl_id`），嵌套容器逐层递归覆盖。内容不在脏区体系内，
命中后走整帧重绘；`build_content_children` 重建内容后旧 `id` 立即失效。

## 模态焦点域

Dialog 打开时，键盘焦点被**封闭**在其作用域内：`Tab`/`Shift-Tab` 只在弹窗内可聚焦件循环、出不去；
关闭（含 `Esc`）后焦点**归还**给打开前的焦点件。嵌套弹窗由模态栈逐层各压各弹。内容子件（不在主注册表）
的可聚焦 id 经 `Widget::focusable_inner_ids` 钩子纳入作用域。见 [键盘焦点导航 focus_navigation](focus_navigation.md)。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Popup 弹出面板](popup.md)
- [Notification 通知](notification.md)
- [Button 按钮](button.md)
- [List 列表——浮层里的 List / GridView 抬起提交见 list.md 同名节](list.md)
