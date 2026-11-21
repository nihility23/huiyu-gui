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

本件与 List **共用同一套数据接口与同一个虚拟化基座**（M31·D1/D2 的 `visible_cell_range`）：`data:` /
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

## GridItemLayout（子节点）

| 说明 |
|------|
| 单元委托模板容器。工厂取其**第一个子节点**作为单元模板按数据逐格实例化；模板内用 `$字段名` 取当前项字段、`$index` 取序号。直接写 `GridItemLayout { Label { … } }`（不给外层布局）同样可用——此时模板就是那个 `Label`。 |

支持的模板形状：

- `Label` / `Text`：单元内一行文本，支持 `$字段` / `{{字段}}` / `$index`、`font-size`、`color`（可写渐变）、
  `h-align`（缺省**居中**）。**不做超宽省略**——本件没有 `elide`，文本比单元宽会被裁剪在单元外，
  需要截断请缩短文案或加宽 `min-cell-width`；
- `Image`：`src` 里的 `$字段` 会先插值再取图，按单元框**等比居中缩放**，位图按路径缓存（一万格同图只解码一次）；
- **一层** `VLayout` / `HLayout` / `BoxLayout` / `GridLayout` / `FrameLayout`：图上文下、图左文右两种主流形状。
  主轴分布复用与 List 行模板**同一套** `layout_util` 口径（`space` / `padding-*` / `justify-content` / `weight`），
  交叉轴复用 `layout_util::v_shift` / `h_shift`。

::: warning 模板高度决定行步进
`GridItemLayout` 自身或其首个子节点写了 `height` ⇒ 该值**优先于** `cell-height` 成为行步进。
两者不一致时表现为「单元之间的缝隙比想象的大/小」，请只写一处（推荐写在模板上，改模板即改行高）。
:::

## GridView Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 抬起后命中某个单元时（单元级） | `event.item_index` = **源数据下标**；`event.item_data` = 该格 `display_value`；`event.item_data_any` 可 downcast 为绑定数据结构体 |
| @select / @change / @scroll / @drop | 与 List / Tree / Table 同一族数据组件事件名（已在 catalog 登记），**本件首版不派发** | — |

## 虚拟可视区间（M31·D4）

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

### 结构读数出口 `virtual_stats()`（M93·H54）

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

首版（M31·D4）刻意只做「能编译、能滚、能点、能虚拟化」，以下都是**未接**而非「已支持」：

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
- **运行期态自述未接**（M41·R1 / M69·H29）：只用 `with_widget_by_id` 灌过数据、DSL 里没写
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

## 相关组件

- [List 列表](list.md)（一维行流 + 排序过滤代理 + 行拖拽）
- [Table 表格](table.md)
- [GridLayout 网格布局容器](container.md)
- [ScrollView 滚动容器](scrollview.md)
