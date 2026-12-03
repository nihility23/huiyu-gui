# GridView 网格视图

## 概述

网格视图（GridView）是**模型驱动的二维单元流**：数据由 Rust 模型字段绑定，单元外观由 `GridItemLayout`
子模板定义，单元按列数折行、整行推进，内容超出高度时自带纵向滚动。

与两个近邻的分工：

| 组件 | 是什么 | 什么时候用 |
|------|--------|------------|
| [List](list.md) | 模型驱动 + 虚拟化的**一维行流** | 每条目占满一行（消息、订单、通讯录） |
| **GridView** | 模型驱动 + 虚拟化的**二维单元流** | 卡片墙、图标网格、相册、商品格子 |
| [GridLayout](container.md) | **静态容器**（子件写死在 DSL 里） | 表单格、工具面板等固定几行几列，无模型、无滚动 |

本件与 List **共用同一套数据接口与同一个虚拟化基座**（`visible_cell_range`）：`data:` /
`model:` 的写法、`$字段` 插值语法、事件携带的字段全部一致，把 List 换成 GridView 不需要改一行 Rust。
差别只在「一维行流 → 二维单元流」这一层折叠。

## 代码演示

### 固定列数

```qml
GridView {
    width: match_parent
    height: 240px
    columns: 4
    cell-height: 76px
    cell-gap: 8px
    data: {{grid_data}}               // 绑定 Vec<AcListItem>
    @click: "click_grid_item"
    GridItemLayout {
        VLayout {
            height: 76px width: match_parent space: 4px padding: 8px
            Label { text: $index font-size: 12px color: #909399 }
            Label { text: $name weight: 1 font-size: 15px color: #303133 }
        }
    }
}
```

```rust
#[callback]
async fn click_grid_item(&mut self, index: usize, item_value: value::ItemValue<AcListItem>) {
    info!("cell {} = {:?}", index, item_value.as_struct());
}
```

### 列数自适应（窄屏自动减列）

不写 `columns`、改写 `min-cell-width`：容器变宽就多列、变窄就减列，**列数由宽度反推**，
窗口 resize / 分屏拖动都不需要应用侧参与。

```qml
GridView {
    width: match_parent height: 200px
    min-cell-width: 160px            // 单格最窄 160px，放不下就换成更少的列
    cell-height: 64px
    item-count: 200                  // 不绑数据也能跑：静态档位
}
```

## GridView Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| data | 数据集合（绑定 `Vec<T>`，T 需 `#[derive(FieldAccessor)]`） | — | — | — |
| item-count / count | 静态单元数量（不绑数据时按它画空格，与 List 同用法） | number | — | — |
| columns | 显式列数。写了就由它说了算，`min-cell-width` 不再生效 | number | ≥ 1 | 不写 = 自动 |
| min-cell-width | 自动档的单格最小宽度：`列数 = floor((可用宽 + gap) / (min-cell-width + gap))` | number (px) | — | 不写 = 1 列 |
| cell-width | 单格宽度。不写 = 把可用宽度按列数均分（不会超出组件宽度） | number (px) | — | 均分 |
| cell-height | 单格高度。`GridItemLayout` 模板自报 `height` 时以模板为准 | number (px) | — | 90px |
| cell-gap | 单元间距（横纵同值）：相邻单元之间额外留白，行末与列末不补 gap | number (px) | — | 0 |
| delegate-mode | 单元渲染档：`draw` = 宿主自绘（只认 `Label` / `Image` / 一层布局）；`widgets` = 注入**真实件**（任意 tag、事件、伪类都生效，见下节） | enum | `draw` / `widgets` | `draw` |
| background-color | 容器底色（未写时用列表底色；也是 `cell-gap` 缝隙露出的颜色） | string | 颜色值 / 渐变 | 主题色 |
| cell-background-color | 单元底纹（悬停/选中色优先级更高，见下） | string | 颜色值 / 渐变 | 主题色 |
| border | 外框总开关，也可写 `1px solid #ccc` 简写；`false` 只关外框 | bool / 简写 | `true` / `false` | 画主题边框 |
| border-width | 边框宽度 | number (px) | — | 1px |
| border-color | 边框颜色 | string | 颜色值 / 渐变 | 主题色 |
| border-radius | 圆角半径（同时作用于外框与每个单元，并被钳到不超过单元短边一半） | number (px) | — | 0 |
| id | 组件字符串 id | string | — | — |

::: tip 尺寸口径
- **行步进** = 单元高 + `cell-gap`，绘制 / 命中 / 滚动区间全部按它推进（不是单元高）；
- **内容总高** = 行数 × 行步进 - `cell-gap`，末行之后不留空白，滚动条长度与可滚上限同出一条算式；
- 负数 `cell-gap` 被忽略（会让单元互相压盖并破坏命中反算）。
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

## GridItemLayout（子节点）

| 说明 |
|------|
| 单元委托模板容器。工厂取其**第一个子节点**作为单元模板按数据逐格实例化；模板内用 `$字段名` 取当前项字段、`$index` 取序号。直接写 `GridItemLayout { Label { … } }`（不给外层布局）同样可用——此时模板就是那个 `Label`。 |

支持的模板形状：

- `Label` / `Text`：单元内文本，支持 `$字段` / `{{字段}}` / `$index`、`font-size`、`color`（可写渐变）、
  `h-align`（缺省**居中**）。写 `multiline: true` 时按单元宽软换行（行高 = `line-height` 或 `font-size + 4`，
  与 Label::render_multiline 贴顶同口径），可配 `max-lines` 截断行数、`elide: start/middle/end` 补省略号；
  不写 `multiline` 则单行居中，不做超宽省略——需要截断请缩短文案或加宽 `min-cell-width`；
- `Image`：`src` 里的 `$字段` 会先插值再取图，按单元框**等比居中缩放**，位图按路径缓存（一万格同图只解码一次）；
- **一层** `VLayout` / `HLayout` / `BoxLayout` / `GridLayout` / `FrameLayout`：图上文下、图左文右两种主流形状。
  主轴分布复用与 List 行模板**同一套** `layout_util` 口径（`space` / `padding-*` / `justify-content` / `weight`），
  交叉轴复用 `layout_util::v_shift` / `h_shift`；容器支持 `background-color` 铺底，以及
  `border` 简写（`1px solid #xxx`，或 `border-color` + `border-width` 分写）+ `border-radius` 描边
  （解析与工厂 `WidgetFactory::parse_border` 同一口径；有圆角走圆角描边，直角走四矩形描边）。

::: warning 模板高度决定行步进
`GridItemLayout` 自身或其首个子节点写了 `height` ⇒ 该值**优先于** `cell-height` 成为行步进。
两者不一致时表现为「单元之间的缝隙比想象的大/小」，请只写一处（推荐写在模板上，改模板即改行高）。

模板高度写**数据插值**（如 `height: {{text_h}}`）时进入**逐行可变高**档：每行步进取该行各单元
插值结果的最大值（矮卡不裁、高卡不叠；插值权威，`cell-height` 不设下限，全部解析失败才落回
`cell-height`）。可视区间 / 单元矩形 / 命中 / 内容总高 / 滚动条全部走同一张顶缘前缀表
（基座 `virtual_view::visible_row_range_var`，与等距算式同模块唯一出口），数据或模板变化即重算。
:::

## GridView Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 抬起后命中某个单元时（单元级） | `event.item_index` = **源数据下标**；`event.item_data` = 该格 `display_value`；`event.item_data_any` 可 downcast 为绑定数据结构体 |
| @select / @change / @scroll / @drop | 与 List / Tree / Table 同一族数据组件事件名（已在 catalog 登记），**本件首版不派发** | — |

## 虚拟可视区间

每帧只遍历**该画的那几格**：单元循环上界取自全仓唯一的虚拟化算式
（`huiyu-gui-core/src/component/virtual_view.rs` 的 `visible_cell_range`），不是单元总数。

| 输入 | GridView 侧取值 | 备注 |
|------|-----------------|------|
| 单元总数 | `effective_cell_count()` | 与 `data.len()` / `item-count` 同源 |
| 列数 | `column_count()` | **恒 ≥ 1**：返 0 会让基座直接给空区间，表现为「一格都不画」，是最难排查的形状 |
| 行步进 | `row_pitch()` = 单元高 + `cell-gap` | 与绘制 / 命中同一把尺 |
| 视口高 | 组件 `height` | 滚动条滑块长度、可滚上限走同一条 `content_extent()` |
| 滚动偏移 | `scroll_offset` | 区间跟着平移 |
| 缓冲 | 上下各 1 行 | 兜住视口顶那半行；多出的格落在裁剪区外，逐像素不可见 |

基座会把区间边界**钳到整行**（`start`/`end` 各乘列数再按单元总数截断）：半行露头时整行都画，
否则网格右侧会缺一列。一万单元 / 视口 200px / 行步进 80px 时每帧只走约 6 行 × 列数个单元。

::: warning 不要再写第二套裁剪
应用侧（或后续新组件里）**禁止**再写 `if row >= start && row < end { … }` 之外的私有视口判据——
「滚动条动了、单元不动」「点这格亮的是上一格」这类错位全都源于绘制与命中各算各的。
:::

### 结构读数出口 `virtual_stats()`

与 [List](list.md#结构读数出口-virtual_statsm93h54) / [Tree](tree.md#结构读数出口-virtual_statsm93h54)
共用同一个返回结构 `virtual_view::VirtualStats`；本件的 `total` 是**单元数**（不是逻辑行数）：

| 字段 | GridView 侧取值 |
|------|-----------------|
| `total` / `walked` / `first` | `effective_cell_count()` / `visible_cells().len()` / `.start` |
| `offset` / `max_offset` | `scroll_offset` / `get_max_scroll_offset()` |
| `extent` | `content_height()`（逻辑行数 × `row_pitch()`，含末行不留间距） |

`walked` 天然带列数，故它是「本帧真正实例化的格子数」——比 `ceil(height / row_pitch) × columns`
的自估更可信，因为后者漏了基座把区间**钳到整行**那一档（半行露头时整行都画）。只读、不改状态。

金标 `virtual_stats_mirror_the_single_visible_range_formula`：与 `visible_cells()` 逐字段同源；
消费侧现场见示例 `ui/ac/m93_perf_probe` 的 2000 项定列段。

## 真实件委托档（`delegate-mode: widgets`）

单元默认由本件**自绘**（`draw` 档），只认 `Label` / `Image` 与一层容器。写 `delegate-mode: widgets`
后改为**真实件**：工厂把 `GridItemLayout` 模板克隆注入组件树，单元里的 `Button`、`:hover`、
任意 tag、`@click` 全部生效——代价是每个可视格一份真实件，不再是全网格共享一份模板。

注入由 `WidgetFactory::expand_grid_content` 统一完成，**只注入视口附近那一窗**：

| 概念 | 取值 | 说明 |
|------|------|------|
| 可视区间 | `visible_cells()` | 虚拟化基座算出，带 1 行 overscan |
| 注入窗口（烘窗） | `bake_window()` = 可视区间 **上下各多 2 行** | 多烘的格被网格矩形裁掉（主渲染递归的 GridView 分支自带 `push_clip`），肉眼不可见 |
| 滚动判据 | `sync_action()` | 可视区间仍被烘窗**包含** ⇒ `Translate`（只挪位置）；越出 ⇒ `Rebake`（一次整树重建） |
| 数据变更 | 签名（项数 + 模板引用字段的值） | 签名不变且烘窗仍覆盖可视区 ⇒ 一件不换 |

::: tip 为什么是「多烘两行」而不是「画多少烘多少」
注入件的代价不在件数，而在**整树重建**（一次 `locate` + 全量 `build_widgets_for_view_sync`）。
按可视区间精确烘时，滚轮每跨一行就重建一次；留两行缓冲后，跨行滚动落在缓冲里只做平移，
约每 3 行才付一次重建。缓冲行数取 2 是「重建频率降到 1/3」与「多常驻约 40% 件」的折中。
:::

::: warning 本档要求网格是**主注册表件**
不能嵌在 ScrollView / Dialog / Tab / Badge / Splitter 等「宿主自持子件」的容器里：那些容器里的件
既不进主注册表、也不走主渲染递归，注入件拿不到 widget。工厂定位不到网格节点时会把该网格**降级回
自绘档**并 WARN 一次（功能完整，只是丢掉「模板内任意 tag」这一项）。
:::

## 索引口径（重要）

| 出口 | 报的是 | 说明 |
|------|--------|------|
| `event.item_index`（@click） | **源数据下标** | 回调要拿去索引模型里的 `Vec` |
| `event.item_value` / `item_data_any` | 该格对应的**那条数据** | 与上者同源 |
| `get_selected_index()` | **源数据下标** | 与 List 的 D5 口径一致，将来接排序/过滤代理时语义不变 |
| 模板里的 `$index` | **视图单元号** | 说的是「屏幕第几格」 |
| 悬停高亮 | **视图单元号** | 鼠标位置的投影 |

首版没有排序/过滤代理，**源下标 == 视图单元号**，两个口径当前取值相同（写死口径是为了接代理时不必改语义）。

## 交互与滚动

| 交互 | 行为 |
|------|------|
| 滚轮 / 触屏滑动 | 整网格纵向滚动，即时落位（见下方取舍） |
| 拖动右侧滑块 | 1:1 直接落位；拖拽期间吞弃合成滚轮增量（防叠加成 2 倍速） |
| 按下单元 | 只记录「待提交」，**抬起后的 MouseClickEvent 才**落定选中并派发 @click ⇒ 按下拖动滚动不会误触某格 |
| 点单元缝隙 | 算作上一单元的外延，不会点不动；越过列数的位置不命中（最后一行不满时右侧空白不算单元） |
| 悬停 | 逐格高亮，底纹优先级 **选中 > 悬停 > `cell-background-color` > 主题** |

## 已知取舍与缺口（如实登记）

首版刻意只做「能编译、能滚、能点、能虚拟化」，以下都是**未接**而非「已支持」：

- **`height: wrap_content` 不随内容撑开**：布局层没有本件的 `wrap_content` 估算分支，写了只会拿到
  缺省高度（50px）。**请写显式像素高度**——本件的定位就是「定高视口 + 内部滚动」，与 List 同口径。
- **无渐进 / 惯性动画**：滚轮增量即时落位。List 的 `scroll-easing` / `scroll-inertia` 那套
  `ScrollAnim` 泵没有为 GridView 开臂（开了要同时改 registry 的三处动画驱动点），首版不做。
- **不支持排序 / 过滤代理**：D5 的 `sort-by` / `filter-by` 目前只落在 List，本件没有这些属性
  （catalog 的 `GridView` 属性表就是按工厂实际消费点登记的，没有登记即没有）。
- **不支持行拖拽重排**（`draggable`）与 OS 文件拖入（`drop-target`）。
- **无空态文案**：`data` 为空 ⇒ 画 0 格（铺底 + 外框照旧、不出滑块），没有 `empty-text` /
  `demo-when-empty` 可用。
- **无键盘与无障碍**：不在可聚焦白名单（`focus_util::is_focusable_tag`）内——该白名单的口径是
  「只列实际具备键盘语义的组件」，本件还没有方向键 / 回车选格的语义，故不入列；也没有
  `accessible-role` 缺省值。需要键盘可达请用 List。
- **内嵌支持只覆盖 ScrollView**：ScrollView 内容区里的 GridView 已接通按下 / 悬停 / 滚轮 /
  抬起提交 / 释放复位；但**没有**接 Tab 页内与 Splitter 面板内，也没有接宿主对网格自身滑块的拖拽转发
  （与内嵌 List 同口径——滑块拖拽只在顶层生效）。
- **无命令式按 id 门面**：List 有 `global_api::with_list_by_id`，本件暂无 `with_grid_by_id`；
  要命令式换数据请用 `data:` 绑定（推荐）或 `with_widget_by_id::<GridView, _>`。
- **运行期态自述未接**：只用 `with_widget_by_id` 灌过数据、DSL 里没写
  `data:` 绑定的网格，在整树重建（resize / DPI / 热重载）后会是空的。**用 `data:` 绑定即无此问题**
  （重建路径会从模型重推）。

门禁测试（`grid_view::tests`）：

| 测试 | 钉住的事实 |
|------|------------|
| `column_count_never_zero_and_prefers_explicit` | 显式 `columns` 优先；自动档反推正确；非法宽度退化 1 列而非 0 列 |
| `ten_thousand_cells_only_walk_the_visible_range` | 一万单元只遍历屏上那几行，且真正落到绘制指令的矩形数是常数级 |
| `virtual_stats_mirror_the_single_visible_range_formula` | 对外读数口与基座区间逐字段同源（2000 项 / 4 列 / 深滚段） |
| `scrolled_to_bottom_paints_the_last_cell_row` | 滚到底时区间末尾就是最后一行（不漏尾行、不多拖一屏空白） |
| `hit_test_resolves_row_and_column` | 行列反算与绘制矩形互逆 |
| `empty_or_degenerate_geometry_draws_no_cells_and_no_thumb` | 空数据 / 零高 / 零步进时既无一格也无一笔滑块 |
| `click_commits_source_index_and_scrollbar_press_selects_nothing` | 按下到抬起才提交、报源下标；按滑块不选格 |
| `dsl_grid_attrs_reach_fields` | DSL 属性经工厂臂真落到字段（端到端） |
| `delegate_cells_render_interpolated_text` | 委托模板画的是插值结果，不是 `$name` 字面量 |
| `host_registers_grid_in_mouse_paths` | registry 的 hover 白名单与 ScrollView 的交互白名单都登记了本件（漏一处即静默失效） |
| `factory_skips_delegate_template_tag` | `GridItemLayout` 已进 widget_factory 的**五条**模板跳过臂（漏一条即把模板建成真实件 / 画出幽灵块） |
| `widget_delegate_rebakes_when_visible_leaves_baked_window` | 判据三档：烘窗与可视区重合时跨出即重烘、未跨出只平移、自绘档永远 Idle |
| `widget_delegate_translates_inside_bake_buffer` | 缓冲窗口径：跨行但仍在缓冲里只平移；越出必重烘；末尾按 `item-count` 钳住不越界 |

## 相关组件

- [List 列表](list.md)（一维行流 + 排序过滤代理 + 行拖拽）
- [Table 表格](table.md)
- [GridLayout 网格布局容器](container.md)
- [ScrollView 滚动容器](scrollview.md)
