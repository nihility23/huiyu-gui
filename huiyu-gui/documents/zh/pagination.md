# Pagination 分页

## 概述

分页（Pagination）用于将大量数据按页展示并提供翻页操作。组件由若干功能块横向排布组成：

- **总条数**：`共 N 条` 文本
- **首页 / 尾页**按钮
- **上一页 / 下一页**按钮（`<` / `>`）
- **页数卡片**：`1, 2, …, N` 省略号样式的页码卡片（**始终显示，不可关闭**，展示数量由 `pager-count` 控制）
- **每页条数**：`10条/页`、`20条/页` … 内联选择
- **跳转**：`跳转至 [输入框] Go`，输入页码后回车或点击 Go 提交

> 除**页数卡片**外，其余功能块均可通过 `show-*` 属性独立配置显隐。

## 代码演示

### 基础用法

显示总条数、首页/尾页、每页条数选择、跳转框（默认组合）：

```qml
Pagination {
    total: 95
    page-size: 10
    current: 1
    width: match_parent
    height: 40px
    @change: "on_page_change"
    @sizechange: "on_page_size_change"
}
```

```rust
#[callback]
async fn on_page_change(&mut self, event: &Event) {
    // 页码改变：value 为当前页码（1-based）
    let page = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as usize;
    info!("[Pagination] current page = {}", page);
}

#[callback]
async fn on_page_size_change(&mut self, event: &Event) {
    // 每页条数改变：value 为新的每页条数
    let size = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as usize;
    info!("[Pagination] page size = {}", size);
}
```

### 多页省略号

总页数超过 `pager-count`（默认 7）时，自动折叠为「首页 + 省略号 + 当前页邻域 + 省略号 + 尾页」：

```qml
Pagination {
    total: 500
    page-size: 10
    current: 5
    width: match_parent
    height: 40px
}
```

### 自定义页码槽位数

`pager-count` 决定页码区**最多显示多少个槽位**：一个槽位 = 一个页码卡片或一个省略号，首页与尾页各占一位。默认 `7`，即 `1 … 49 50 51 … 100` 这种七格形态。

总页数不超过槽位数时全部平铺、不出现省略号；超过时固定占满槽位数，并按当前页位置在三种形态间切换：

| 当前页位置 | 形态（100 页、`pager-count: 7`） | 省略号 |
|---|---|---|
| 靠左：`current ≤ 槽位数 − 2` | `1 2 3 4 5 … 100` | 仅尾部 |
| 居中 | `1 … 49 50 51 … 100` | 两侧 |
| 靠右：`current ≥ 总页数 − 槽位数 + 3` | `1 … 96 97 98 99 100` | 仅前置 |

同一批数据只改 `pager-count` 时，卡片总数随之变化，当前页位置不变：

| pager-count | 100 页、当前第 50 页 |
|---|---|
| 5（最紧凑） | `1 … 50 … 100` |
| 7（默认） | `1 … 49 50 51 … 100` |
| 9 | `1 … 48 49 50 51 52 … 100` |
| 11 | `1 … 47 48 49 50 51 52 53 … 100` |

```qml
// 100 页居中显示，9 个槽位
Pagination {
    total: 1000
    page-size: 10
    current: 50
    pager-count: 9
    width: match_parent
    height: 40px
    @change: "on_page_change"
}
```

```qml
// 最紧凑的 5 槽位：1 … 当前页 … 末页
Pagination {
    total: 1000
    page-size: 10
    current: 50
    pager-count: 5
    width: match_parent
    height: 40px
}
```

```qml
// 页数不够槽位数时不会出现省略号：80 条 / 每页 10 条 = 8 页，全部平铺
Pagination {
    total: 80
    page-size: 10
    current: 3
    pager-count: 9
    width: match_parent
    height: 40px
}
```

运行时也可切换（与 DSL 属性同一解析入口，写后立即重绘）：

```rust
// 把分页组件改成 11 个槽位；id 为 DSL 上的 id 属性或编译期分配的 widget id
registry.set_widget_attr(pg_id, "pager-count", "11");
```

::: tip pager-count 取值
- 生效区间 `[5, 21]`：少于 5 无法同时铺开首尾页与两个省略号，超过 21 在常规行宽内会挤爆一行。
- 偶数自动向上取奇数（`8` → `9`）：省略号左右对称补位，偶数会多出一个半页位。
- 控件宽度不足以容纳设定的槽位数时，按 2 递减自动收缩（最低 5），不把卡片画到控件右边界之外。
- 只影响页码区的展示密度，不改变 `total` / `page-size` / `current` 与 `@change` 语义；切换 `page-size` 后槽位数不变，变的只是页码分布。
:::

> 示例工程：`全部组件示例 → 分页 Pagination` 页内有 `total: 1000 / current: 50` 的 `pager-count: 9` 与 `pager-count: 5` 两行对照，见 `assets/ui/ac/pagination.ui`。

### 显示上一页 / 下一页

`show-prev` / `show-next` 默认关闭，可显式开启：

```qml
Pagination {
    total: 300
    page-size: 20
    current: 8
    show-prev: true
    show-next: true
    page-size-options: "10,20,50,100"
    width: match_parent
    height: 40px
}
```

### 精简模式（仅页数卡片）

关闭总条数、首页/尾页、跳转、每页条数，只保留页数卡片：

```qml
Pagination {
    total: 80
    page-size: 10
    current: 3
    show-total: false
    show-first: false
    show-last: false
    show-jumper: false
    show-size-changer: false
    width: match_parent
    height: 40px
}
```

## Pagination Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| total | 总条数 | number | — | 100 |
| page-size | 每页条数 | number (>0) | — | 10 |
| current | 当前页码（1-based） | number | 自动夹取到 `[1, 总页数]` | 1 |
| pager-count | 页码区最多展示的槽位数（含首尾页与省略号） | number | 生效值取 `[5, 21]` 内奇数 | 7 |
| page-size-options | 每页条数可选项（逗号分隔） | string | 如 `"10,20,50,100"` | `"10,20,50,100"` |
| show-total | 是否显示总条数 | boolean | true / false | true |
| show-first | 是否显示首页按钮 | boolean | true / false | true |
| show-last | 是否显示尾页按钮 | boolean | true / false | true |
| show-prev | 是否显示上一页按钮 | boolean | true / false | false |
| show-next | 是否显示下一页按钮 | boolean | true / false | false |
| show-jumper | 是否显示跳转输入框 | boolean | true / false | true |
| show-size-changer | 是否显示每页条数选择 | boolean | true / false | true |
| background-color | 分页条自身区域底色（铺满组件矩形，用于清除增量重绘残影；与卡片白底融合可设 `#ffffff`） | string | 色值（`#rgb` / `#rrggbb` / `#rrggbbaa` / `rgb()` 等），省略则回落主题背景色 | theme |
| h-align | 控件**内部**元素的水平对齐；`right` 把整条分页贴到自身右缘，空白留在左侧（外层布局的 `h-align` 只对齐组件矩形，不管内部留白） | string | `left` / `right`，其余值回落 left | left |

::: tip 布局与省略号
- 各功能块按「总条数 → 首页 → 上一页 → **页数卡片** → 下一页 → 尾页 → 每页条数 → 跳转」顺序从左到右排布，垂直居中。
- 页码区共占 `pager-count` 个槽位（默认 7）：总页数 ≤ 槽位数时全部显示，否则恒显首尾页并用省略号补位，卡片总数不随当前页漂移。
- 当前页靠左只出现尾部省略号，靠右只出现前置省略号，居中时两侧都有，中间段为「槽位数 − 4」个连续页并以当前页居中。
- 点击省略号向前 / 向后跳转 5 页。
- 页数为 `ceil(total / page-size)`，至少 1 页；切换每页条数会自动将当前页夹取到合法区间。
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

## Pagination Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @change | 点击页数卡片 / 首页 / 尾页 / 上下页 / 省略号 / 跳转提交，导致**当前页码**改变时触发 | `event.value.as_f64()` 取当前页码；`event.widget_id` |
| @sizechange | 点击每页条数选项，导致**每页条数**改变时触发 | `event.value.as_f64()` 取新的每页条数；`event.widget_id` |

::: tip 跳转框交互
- 点击跳转输入框使其聚焦，仅接受数字输入（最多 5 位）。
- 按 **Enter** 或点击 **Go** 提交：解析输入的页码并夹取到合法区间，页码变化时派发 `@change`，随后失焦清空。
- 按 **Esc** 取消输入并失焦，不改变页码。
:::

## 运行时方法（命令式）

组件可通过 widget registry 的 `set_widget_attr(id, name, value)` 动态更新，支持的属性名与上表一致：

| 属性名 | 说明 |
|--------|------|
| `"total"` / `"page-size"` / `"current"` | 更新总条数 / 每页条数 / 当前页码（自动夹取） |
| `"pager-count"` | 页码区槽位数（`[5, 21]` 奇数，越界自动修正） |
| `"page-size-options"` | 逗号分隔的每页条数选项 |
| `"show-total"` / `"show-first"` / `"show-last"` / `"show-prev"` / `"show-next"` / `"show-jumper"` / `"show-size-changer"` | 各功能块显隐（`true`/`false`/`1`/`0`） |
| `"background-color"` | 自身区域底色（色值字符串，非法值保持原值） |

## 空数据与越界页码

`total == 0`（筛选无结果、未读全部读完、后端返回空集）与 `page_size == 0` 同档兜底为 **1 页**，
当前页永远夹在 `[1, 总页数]`：

```qml
Pagination {
    total: {{rows_len}}      // 直接喂模型里的 `Vec::len()`，无需再为分页条单独设钳位字段
    page-size: {{page_size}}
    current: {{page}}
    show-total: true          // 空结果时照实显示「共 0 条」，页数卡片为单页「1」
}
```

::: warning 为什么这里不能 panic
`total` / `page-size` / `current` 三支都走 `set_attr`，而那正是 `{{}}` 绑定回灌的入口 ⇒ 只要把 0
写进 `total`，**不点不碰也会崩**。旧实现的 `page_count()` 只兜了 `page_size == 0` 一支，
`total == 0` 时返回 0，于是 `clamp_current` 里的 `1.clamp(1, 0)` 因 `min > max` 当场 panic。
后果不是崩屏而是**打死 UI 线程并把 `view_ref` 等锁污染成 `PoisonError`**：进程没退、窗口还能拖，
但整屏不再重绘也不再响应任何点击——这种「不崩屏的冻结」比直接退出更难排查。
现在 `page_count()` 与 `clamp_current()` 各有一道兜底（后者额外 `.max(1)`，护住未来新增的 total 语义）。
:::

业务侧口径：分页条的 `total` **只用来算页数**，真实条数由 `show-total` 文案呈现，因此空态下二者可以
不一致（框架不会为了「像个单页」把条数钳成 1）。此前为了避免上述 panic 而在业务侧加的
`*_count.max(1)` / 专用 `pager_total` 钳位字段均可退回真实值。

门禁测试（`pagination::tests`）：`total_zero_via_binding_attr_does_not_panic`、
`page_size_zero_also_yields_one_page`、`empty_total_lays_out_as_single_page_with_real_count`。

泵侧的同类兜底（panic 不再静默冻结整屏）见 [Application 应用与窗口管理](application.md) 的「UI 消息泵的 panic 边界」。

## 每页条数面板的视口自适应

`show-size-changer: true` 时，点「N条/页 ▾」弹出的选项面板是一个 **Overlay**（画在窗口层、不随内容滚动）。
现在它会按视口自行选边：

| 情形 | 面板落位 |
|------|----------|
| 按钮下方放得下 | 锚按钮下沿（与旧版一致） |
| 下方不够而上方够 | **翻到按钮上沿之上**（间距与下挂同值，视觉对称） |
| 上下都不够（窗口被压得很矮） | 贴视口下缘夹取，**宁可盖住按钮也要让选项可见可点** |
| 靠右停靠导致横向越界 | 按视口右缘夹取，不裁掉选项文字 |

面板高 = `选项数 × 28 + 8`（默认 4 项即 120px），宽 = `max(触发按钮宽, 96)`。

::: warning 为什么旧版会「点开什么也没发生」
旧实现恒把面板锚在触发按钮**下沿**，既不看窗口下缘也不看父容器。而「表格 + 分页条」的标配排版里
分页条就贴在客户区底部 ⇒ 面板整块掉到屏外，用户只看见按钮变成上箭头，选项一条也看不见，
等于这个入口是坏的（业务侧无可接受的绕过，只能关掉 `show-size-changer`）。

翻转结果在**注册 Overlay 的那一刻**算定并钉住（`size_panel_placed`）：Overlay 的绘制与命中闭包捕获的是
注册时的矩形，若事后按 `elements()` 现算，触发按钮的排版已随展开态变过，绘制与命中就会拿到两份矩形，
表现为「看得见却点不中」。收起（再点按钮 / 选中一项 / 滚动 / 点外部）即弃掉定锚，下次展开重算。
:::

::: tip 视口从哪来
顶层组件用窗口的逻辑尺寸（`window_width/height`），`ScrollView` 内部件用画布逻辑尺寸（Overlay 本就直接
画在窗口层）。两者任一为 0（窗口尚未收到过 resize）时视为「尺寸未知」，退回旧口径而不做夹取，
避免面板被「夹」到坐标原点盖住整条分页栏。

更彻底的口径是面板几何统一由 Overlay 宿主提供（当前 Select / Cascader / DatePicker / ColorPicker /
TreeSelect 同样只能自己算锚点，且都不做翻转），那是一项跨组件的重构，本轮只先修 Pagination。
:::

门禁测试（`pagination::tests`）：`size_panel_flips_above_trigger_when_no_room_below`、
`size_panel_clamped_into_viewport_when_both_sides_tight`、`size_panel_clamps_x_into_viewport_right_edge`、
`overlay_entry_pins_flipped_geometry_for_hit_testing`、`unknown_viewport_keeps_legacy_anchor`。

## 命令式分页态跨整树重建存活

`total` / `page-size` / `current` 三项都是 `#[bind(skip)]`：既不吃 `{{}}` 绑定宏的自动通道，也不在 DSL 之外
留下任何模型副本。业务用命令式通道写进去的值（后端 `total_size`、自己的页码状态）**只活在组件实例里**，
而整树重建会 `widget_registry.clear()` 后按 DSL 重新建件 ⇒ 新实例回到 DSL 初值。

触发重建的不止 resize：**动态建窗**（`navigate_to_view` 新开窗口 / `open_modal_view`）与原地导航都会在
视图注册、`on_create` 跑完之后再走一次 `build_widgets_for_view_sync`。故典型故障是
「`on_create` 里灌好的分页态，窗一显示就没了」：表格有行、分页条却只剩第 1 页、总条数也不对。

现在 Pagination 经 的**运行期态自述**钩子把这三项搬过重建：

| 阶段 | 行为 |
|------|------|
| 采集（`clear()` 之前） | `runtime_state_snapshot(bound_attrs)` 逐项认领：该项**无 `{{}}` 绑定**才进载荷 |
| 回注（数据 RE-SYNC 与绑定重放**之后**） | 按 `total → page-size → current` 顺序写入，再 `clamp_current()` |
| 事件基准 | 回注末尾 `commit_snapshot()`：重建不是用户交互，**不得**让重建后的第一次点击拿 DSL 初值当「变更前」而多派一次 `@change` / `@sizechange` |

::: tip 为什么必须逐项判、而不是整件放弃
三项可以只绑一部分（如 `total: {{rows_len}}` 而页码由业务自己管）。已绑定那一项归模型所有，
快照再认领就会用重建前的旧值盖掉绑定重放刚推下来的新值；未绑定的那几项仍须照搬。
:::

页码按**搬来的总数**夹取，`total == 0` 的空态同样兜到 1 页（与上一节 同口径，不 panic）。

门禁测试（`pagination::tests`）：`imperative_paging_state_survives_rebuild`、
`bound_paging_attrs_are_left_to_the_model`、`restored_current_is_clamped_to_restored_total`。

同一批补齐的还有 [Table 行集](table.md#命令式行集跨整树重建存活) 与
[List 行集](list.md#命令式行集跨整树重建存活)。

## 相关组件

- [Table 表格](table.md)
- [Select 下拉选择](select.md)
