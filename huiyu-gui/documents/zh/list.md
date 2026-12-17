# List 列表

## 概述

列表（List）以模板化的方式渲染一组数据。数据由 Rust 模型字段绑定，条目布局由 `ListItemLayout` 子模板定义，模板内可用 `$字段` 引用当前项字段、`$index` 引用序号。

## 代码演示

### 基础用法

```qml
List {
    width: match_parent
    height: 260px
    item-height: 40px
    data: {{data}}               # 绑定 Vec<ZooData>
    ListItemLayout {
        HLayout {
            height: 40px
            space: 8px
            Label { text: $index }
            Label { text: $name weight: 1 }
            Button { text: "View" @click: "click_list_item" }
        }
    }
}
```

```rust
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooData {
    pub id: u64,
    pub name: String,
}

#[callback]
async fn click_list_item(&mut self, index: usize, item_value: value::ItemValue<ZooData>) {
    info!("item {} = {:?}", index, item_value.as_struct());
}
```

### 静态条目数

不绑定数据时，可用 `item-count` 声明条目数量，配合模板渲染占位内容。

```qml
List {
    width: match_parent
    height: 200px
    item-count: 10
    ListItemLayout {
        Label { text: "Item" }
    }
}
```

## List Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| data | 数据集合（绑定 `Vec<T>`，T 需 `#[derive(FieldAccessor)]`） | — | — | — |
| item-count / count | 静态条目数量 | number | — | — |
| item-height | 单条目的固定高度 | number (px) | — | — |
| row-gap | 行间距：相邻两行之间额外留出的垂直空白（行高本身不变，末行之后不留） | number (px) | — | 0 |
| background-color | 背景色 | string | 颜色值 | — |
| border | 外框总开关，也可写 `1px solid #ccc` 简写（同时给出宽度与颜色）；`false` 只关外框、不影响行线 | bool / 简写 | `true` / `false` | — |
| border-width | 边框宽度 | number (px) | — | 1px |
| border-color | 边框颜色 | string | 颜色值 | 主题色 |
| border-radius | 圆角半径 | number (px) | — | 0 |
| row-line | 行分隔线开关（每行底缘横线）；写 `row-line-color` / `row-line-width` 任一也会开启 | bool | `true` / `false` | `false` |
| row-line-width | 行分隔线宽度 | number (px) | — | 1px |
| row-line-color | 行分隔线颜色（支持渐变）；未写时回退 `border-color` → 主题边框色 | string | 颜色值 / 渐变 | 主题色 |
| scroll-easing | 滚动渐进（缓动）曲线开关：滚轮/触屏逐格输入补间追及到位 | string | `on` / `off` | `on` |
| scroll-inertia | 惯性（fling）开关：连续滚动松手后按末速度指数衰减滑行 | string | `on` / `off` | `on` |
| :hover 块 | 条目悬停背景（background-color） | — | 颜色值 | 主题色 |
| :clicked 块 | 条目选中（锁定）背景（background-color） | — | 颜色值 | — |
| elide | **行内 Label 文本**超行宽时的省略号方向（单行，与 Label 同源） | string | start / middle / end / none | none |
| max-lines | 行内 Label 文本最多行数（`0`=不限；行标签单行，`>0` 时截断、按 elide 加 `…`） | number | ≥ 0 | 0 |
| empty-text | 空数据时画在内容区中央的一行提示文案（纯空白视为未写） | string | — | 不写 = 不画 |
| demo-when-empty | 空数据时是否兜底画 5 行行模板**预览**（仅供文档 / 设计期看排版，见下） | bool | `true` / `false` | `false` |
| sort-by | 排序字段名（取该项的 `$字段` 值比较；未写或取不到时回落到 `display_value()`）。空 = 不排序 | string | 字段名 | 不写 |
| sort-order | 排序方向，仅在写了 `sort-by` 时生效 | string | `asc` / `desc` | `asc` |
| filter-by | 过滤匹配的字段名。空 = 拿 `display_value()` 比 | string | 字段名 | 不写 |
| filter-text | 过滤关键词（大小写不敏感的「包含」）。空 = 不过滤（回到全量，不是白屏） | string | — | 不写 |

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

## 行分隔线与边框

行分隔线默认**不画**（保持既有列表外观），三种写法都会开启：

```qml
// 1) 只开线，颜色/宽度取默认（回退 border-color → 主题边框色）
List { row-line: true ... }

// 2) 只配颜色或宽度：配了任一项即视为「要画这族线」
List { row-line-color: #ebeef5 ... }

// 3) 完整样式
List { row-line: true row-line-width: 1px row-line-color: #ebeef5 ... }
```

线贴每行底缘绘制，随内容一起滚动，并被裁剪在 List 边界内；`row-line: false` 优先关闭（即使配了颜色/宽度）。

外框与行线互相独立：

```qml
// 只要行线不要外框
List { border: false row-line: true row-line-color: #ebeef5 ... }

// 外框用简写一次给全
List { border: 1px solid #dcdfe6 border-radius: 8px ... }
```

## 行间距（row-gap）

```qml
List { item-height: 44px row-gap: 6px row-line: true row-line-color: #ebeef5 ... }
```

`row-gap` 只加宽**行与行之间的缝隙**，不改变行本身：

| 项目 | 口径 |
|------|------|
| 行高 / 行背景 / 行内容 / 行分隔线 | 仍是 `item-height`（或行模板 `height`），不受 gap 影响 |
| 行步进 | 行高 + `row-gap`，渲染与命中/悬停/拖拽插入线全部按它推进 |
| 内容总高 | 条目数 × 步进 - `row-gap`，末行之后不再补空白 |
| 缝隙观感 | 露出 List 底色（`background-color`，未配置时为列表底色）。普通行底色默认与它同源，所以**静止时只看得出「行距变大」**；要看见分隔带请配 `row-line` 行线，或让行底色不同（`:hover` / `:clicked` 块的高亮只铺行高，悬停/选中时缝隙才显形） |
| 点击缝隙 | 算作上一行的延伸，不会点不动 |

负值会被忽略（会让行互相压盖并破坏命中反算）。未写 `row-gap` 时行为与旧版完全一致。

## 行模板插值作用域

行模板（`ListItemLayout` 及 Table/Tree/GridView 的行/单元格模板）里的取值有明确作用域：

| 写法 | 含义 | 说明 |
|------|------|------|
| `$index` | 当前行序号（视图行号） | 排序/过滤代理生效时仍按屏幕行号从 1 连排 |
| `$field` | 当前数据项的 `field` 字段值 | 推荐写法；字段不存在时保留原文（`$100`、未知字段不受影响） |
| `$row.field` | 与 `$field` **完全等价** | 显式行作用域前缀，避免与视图级/局部变量撞名；Tree 只认这种显式前缀形态 |
| `$name` | 数据项显示值 | 带 `name` 字段时优先取真实 `name` 字段，否则回退 `display_value()` |
| `{{field}}` | 兼容旧写法 | 构建期可能被视图级属性绑定消费（字段名不属视图模型时会被替换为空） |

- **推荐**：行数据取值一律写 `$field` 或 `$row.field`。
- 模板文本中出现 `{{...}}` 时，框架会按「组件 id + 模板」**只告警一次**（日志 `warn`），提示改用 `$field`/`$row.field`；不改变现有 `{{}}` 的解析行为以保持兼容。
- 未知字段、`$100` 等字面量**原样保留**，不会被吞掉或替换成空串。
- 四类行模板语义略有差异：List/GridView 支持 `$field`/`$row.field`，Table 单元格还支持 `$key` 与编辑覆盖值，Tree 的 `$name` 是节点标签且完整字段请用 `$row.field`。详见各组件文档。

## 空数据（empty-text / demo-when-empty）

**空数据默认画 0 行**，与 Table / Tree 的空态口径一致：

```qml
// 空结果显示一行居中提示（占位色，字号 14）
List { data: {{rows}} empty-text: "暂无未读消息" item-height: 44px }
```

改造前的口径是「无数据 + 有行模板 ⇒ 无条件兜底画 5 行」，而行模板的字段插值在 `data` 为空时
整段跳过 ⇒ 这 5 行画的是**模板字面量本身**，实测表现为列表里 5 行「`$info　$time`」，
带行线与悬停高亮，看着像乱码、也像开发残留，用户会当成真消息。

| 写法 | 空数据时的表现 |
|------|----------------|
| 什么都没写 | 0 行：铺底 + 外框照旧（界面不因空数据掉框），不画任何文字，不出现滑块 |
| `empty-text: "…"` | 0 行 + 内容区正中一行提示；`empty-text` 只在行数为 0 时参与，有数据时一笔不画 |
| `demo-when-empty: true` | 画 5 行行模板预览（文档示例 / 设计期看排版用），行高、命中、悬停与绘制同口径 |

::: warning `demo-when-empty` 会把模板源码画上屏
那 5 行没有数据可插值，屏上看到的就是 `$info` / `{{name}}` 这类标记原文。它是**显式**的开发预览
开关，真机数据驱动的页面不要写；要给空数据留内容，请用 `empty-text`（或业务自己灌一行占位数据，
但那样分页与选中都会把这行算作真实条目）。
:::

门禁测试（`list.rs`）：`empty_data_draws_no_rows_and_never_leaks_template_source`、
`demo_when_empty_restores_preview_rows_only_when_asked`、
`empty_text_draws_one_centered_hint_only_for_empty_data`、`dsl_empty_state_attrs_reach_fields`。

## ListItemLayout（子节点）

| 说明 |
|------|
| 列表条目模板容器。其第一个子节点作为条目布局模板，按 `data` 逐条实例化；模板内用 `$字段名` 取当前项字段、`$index` 取序号。 |

::: tip 条目内垂直对齐（v-align）
模板内 `HLayout` 上的 `v-align` 会作用于整行子件：高度小于行高的子件（如 40px 行内的 28px `Button`）在行内居中，
命中区与绘制同步（按钮下沿可点、行顶留白不再可点）。子件自身写 `v-align` 可覆盖模板声明；两者都不写时保持
「叶子贴顶、嵌套布局行内居中」的旧行为。

```qml
ListItemLayout {
    HLayout { height: 40px width: match_parent padding-left: 8px v-align: center
        Label { text: $name weight: 1 height: match_parent v-align: center }
        Button { text: "查看" width: 60px height: 28px @click: "click_list_item" }
    }
}
```
:::

## List Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击某个条目时（条目级） | `event.item_index` = 条目序号；`event.item_data` = 该条 display_value；`event.item_data_any` 可 downcast 为绑定数据结构体 |
| 模板内组件的 @click | 条目内带 handler 的交互组件被点击时 | 额外派发一个 @click，`event.value` = 子组件 handler 名，并携带同样的 `item_index` / `item_data` |

::: tip
回调中通过 `event.item_index` 取序号、`event.item_data_any` downcast 拿到被点击项的完整数据；若点击落在条目模板内某个带 handler 的子组件上，会再多派发一个 `event.value` 为 handler 名的 @click。
:::

::: warning @click 每次都发，不去重「重复选中同一项」
List 每次命中条目都会**无条件**更新 `selected_index` 并派发一个 `@click`，即便点的就是当前已选中项也一样（与 **Tab** /
**RadioGroup** 不同——后者仅在 `selected_index != old_index`（选中项**发生变化**）时才发 `@change`）。

把 List 用作**分类 / 导航侧栏**（点击切换右侧内容）时，重复点同一分类会触发多次回调；若回调里再做 `update_region` 整树重建，
快速连点会排队多条重建消息、反复重建同一子树（曾表现为「切到自绘曲面页时波形被重建为空白」，见 [Canvas/Surface 重绘契约](canvas.md)）。

**推荐应用层去重**（不改框架语义）：视图模型记录当前页码，切换回调开头对「页码未变」直接 `return`。
示例见 `huiyu-gui-example` 的 `ac/all_components`：`apply_category(index)` 开头 `if index == self.current_page { return; }`。
:::

## 数据换源与选中状态

选中、悬停与「待提交点击」都以**行索引**记录，只对当前这批数据有效。`data` 重新下发（切换分类、过滤搜索、增删条目）时：

| 情形 | 行级状态处理 |
|------|--------------|
| 行数变化 | 选中与悬停一并清空——同一索引已指向另一项，保留就会「串」到新数据的同号行 |
| 行数不变（原地刷新） | 保留选中与悬停，仅防越界；抬起时照常提交本次点击 |
| 内容变矮导致滚动偏移越界 | 偏移自动钳回新的可滚上限，避免露出空白、命中行整体错位 |

若换数据后仍要停在某一项，请在数据推送完成后用命令式通道重新指定，而不是依赖旧索引残留：

```rust
global_api::with_list_by_id("ac_category_list", |list| list.set_selected_index(index));
```

## 滚动渐进与惯性

List 自带的纵向滚动（鼠标滚轮 / Android 触屏拖动合成的滚轮增量）默认接入与
[ScrollView](scrollview.md) 同一套滚动动画状态机（FOLLOW 追及 + fling 惯性）：

| 交互 | 行为 | 受控开关 |
|------|------|----------|
| 滚轮逐格 / 触屏拖动 | 增量先汇入动画目标，再沿指数平滑曲线追及到位 | `scroll-easing` |
| 连续滚动后松手 | 采样末速度做惯性滑行，按指数衰减自然停下（撞边不反弹） | `scroll-inertia` |
| 拖拽右侧滚动条滑块 | 1:1 直接落位，期间取消并吞弃滚动动画（防叠加 2 倍速） | — |

`scroll-easing: "off"` 与 `scroll-inertia: "off"` 同时关闭时回到旧的「即时落位」行为（每格一步到位，无任何补间）。
嵌套在 ScrollView 内的 List 共用宿主 `scroll-speed` 倍率，由宿主逐帧驱动其滚动动画。

## 虚拟可视区间

List 每帧只遍历**该画的那几行**：行循环的上界取自全仓唯一的虚拟化算式
（`huiyu-gui-core/src/component/virtual_view.rs` 的 `visible_range`），不是数据条目数。改造前是
`for i in 0..count` 全量遍历 + 行内 `continue` 跳过绘制 ⇒ 一万行仍要跑一万次循环；现在区间外的行
**一次都不访问**，省的是遍历本身（含逐行文本测量与行模板算位）。

| 输入 | List 侧取值 | 备注 |
|------|-------------|------|
| 行总数 | `effective_row_count()` | 含 [demo-when-empty](#空数据empty-text--demo-when-empty) 的兜底预览行，与绘制/命中同口径 |
| 行步进 | `item-height`（或行模板 `height`）+ `row-gap` | **不是行高**——只传行高会让配了 `row-gap` 的列表在末行了望处缺一行，见 [行间距](#行间距row-gap) |
| 视口高 | 组件 `height` | 滚动条滑块长度与可滚上限走同一条 `content_extent()`，三者不会分叉 |
| 滚动偏移 | `scroll_offset` | [渐进 / 惯性](#滚动渐进与惯性)动画每帧推进的就是它，区间跟着平移 |
| 缓冲 | 上下各 1 行 | 兜住视口顶那半行与惯性过冲；多出的行落在裁剪区之外，逐像素不可见 |

::: warning 不要再写第二套裁剪
应用侧（或后续新组件里）**禁止**再写 `if y < top || y > bottom { continue; }` 这类私有视口判据——
「滚动条动了、行内容不动」「点这行亮的是上一行」这类错位全都源于绘制与命中各算各的。需要区间时
用同一个出口（行区间 / 行顶 y / 命中行号三者互逆，已由金标钉住）。
:::

其它行为差异（如实登记）：

- `item-height: 0`（或非法值）⇒ 区间为空、**一行都不画**，而不是把所有行叠画在同一位置；
- 区间可能比旧判据**多包含**裁剪区外的一两行（缓冲行），观感不变；
- 一万行 / 视口 400 / 行步进 50 时每帧只走约 10 行（常驻金标
  `ten_thousand_rows_only_walk_the_visible_range` 同时钉住「区间行数」与「真正落到绘制指令的行数」）；
- 零回归由 `visible_range_covers_every_row_the_old_clip_drew` 扫参钉住：旧判据会画的行，新区间必含。

### 结构读数出口 `virtual_stats()`

上表那张「本帧到底走几行」在**组件外部**同样需要被读到（性能对照页、遥测、业务侧的
「共 N 条 · 本帧渲染 M 行」回显）。但按 `height / item-height` 自估等于抄第二份算式 —— 它不跟
`row-gap`、上下缓冲、[D5 代理档](#排序与过滤代理)同步，早晚会与绘制分叉。因此三家
（`List` / [Tree](tree.md) / [GridView](grid_view.md)）共用**同一个只读回显口**：

```rust
let s = global_api::with_widget_by_id::<List, _>("ac_list", |l| l.virtual_stats());
```

返回 `virtual_view::VirtualStats`（六字段，全部**组装**自上面那张表的既有出口，零新算式）：

| 字段 | 含义 | 口径来源 |
|------|------|----------|
| `total` | 视图行数（代理生效后 ≤ 源条数，**不是**数据条数） | `effective_row_count()` |
| `walked` | 本帧真正遍历的行数 | `visible_row_range().len()` |
| `first` | 区间首行下标 | `visible_row_range().start` |
| `offset` / `max_offset` | 当前 / 可滚上限偏移 | `scroll_offset` / `get_max_scroll_offset()` |
| `extent` | 内容总高 | `content_height()` |

另有 `walk_ratio()`（= `walked / total`，`total == 0` 返 `0.0` 而非 NaN）。**只读、不改任何状态**；
`pub` 于 `List` 而非 `pub(crate)`，因为它的存在理由就是把区间交给外部核对。

金标 `virtual_stats_mirror_the_single_visible_range_formula`：断的是**同源性**（读数与
`visible_row_range()` 逐字段相等）而非具体数值 —— 数值会随缓冲档调整而合法地变，同源不能变。
消费侧现场见示例应用 `huiyu-gui-example` 的 `ui/ac/m93_perf_probe`（100 行与 10000 行同页对照）。

## 排序与过滤代理

列表要「按名称排序 / 搜一下」，最常见的写法是在回调里把 `Vec` 排一遍再推回模型。这条路有两个代价：
一是**动了业务数据本身的序**（别的界面拿到的就是被排过的表），二是每次排序 clone 整表。List 改为
在**组件内部建一张 `view → source` 映射表**，数据一行都不搬：

```qml
List {
    data: {{rows}} item-height: 40px
    sort-by: "name" sort-order: "desc"      // 按 name 字段降序显示
    filter-by: "name" filter-text: {{keyword}}   // 关键词来自搜索框，可绑定
    ListItemLayout { Label { text: $name } }
}
```

| 口径 | 说明 |
|------|------|
| 数据本身 | **永不重排**。`rows` 在模型里保持原序，代理只是一张下标表（`RowProxy`） |
| 生效次序 | **先排序、后过滤**——过滤是「从排好的视图里挑要看的」，反过来会得到「搜一下顺序又乱了」 |
| 比较档 | 字段值能整体解析为数字的按数值比，否则按文本比；**数值档恒排在文本档之前**（混合列不会互相穿插） |
| 关掉的写法 | `sort-by` 留空 = 取消排序，`filter-text` 留空 = 取消过滤，两者都回到全量原序（不是空列表） |
| 未写任何一项 | 映射表落在 `identity` 档且**不分配** `Vec` ⇒ 既有列表一行额外代码都不多跑 |
| 与虚拟化的关系 | 过滤后的行数、内容总高、可滚上限全部按**视图行数**算，走 [D2 的同一个出口](#虚拟可视区间) ⇒ 不会出现「筛剩 3 行却还能拖出一屏空白」 |

### 索引口径（重要）

代理生效后，「第几行」和「第几条数据」不再相等，四个出口各有明确归属：

| 出口 | 报的是 | 理由 |
|------|--------|------|
| `event.item_index`（@click） | **源数据下标** | 回调要拿去索引模型里的 `Vec`，报行号会在换序后指错条目 |
| `event.item_data` / `item_data_any` | 该行对应的**那条数据** | 与上者同源 |
| `selected_index`（含 `set_selected_index`） | **源数据下标** | 选中跟着数据走：排完序高亮仍在同一条上，而不是跳到别的行 |
| 行模板里的 `$index` | **视图行号** | 它说的是「屏幕第几行」，报源下标会画出 1、3、7 这种跳号 |
| 悬停高亮 | 视图行号，且**换序 / 过滤后立即作废** | 悬停是鼠标位置的投影；不清就会看到「排序后原来那行还留着 hover 色」 |

命令式通道同样可用（`field` 传字段名，空串取消）：

```rust
global_api::with_list_by_id("ac_list", |l| l.set_sort("name", "desc"));
global_api::with_list_by_id("ac_list", |l| l.set_filter("name", "ali"));
```

「视图还剩几行」的权威读口是 `List::effective_row_count()`（未过滤时等于 `item_count`，恒等档零额外开销）：
业务侧用它做「共 N 条 / 命中 M 条」的回显即可，**不要**再自己写一遍包含匹配——两份判据迟早分叉。

现场示范见示例应用「列表与树」分类页（`huiyu-gui-example/assets/ui/ac/list_tree.ui` 末尾那段）：
`sort-by` / `sort-order` / `filter-by` 写在 DSL 上，搜索框 `@input` 经 `set_filter` 下发关键词，
两枚按钮切 `sort-order`，状态行按「源条数不变 · 视图 N 行 · 首行是谁」回显——排序与过滤全程
不碰绑定的 `Vec`。

::: warning 三项已知取舍（不是缺陷，是口径）
- **代理生效时行拖拽重排不生效**：`draggable` 的换序回写要的是「视图位 == 源位」的一一对应，
  而代理存在的意义正是否掉这个对应。此时 `reorder_row` 直接早退（数据与映射表都不动），
  要拖拽请先清掉 `sort-by` / `filter-text`。
- **`Tree` 不接本代理**：树的行序是「展开状态的前序遍历」，与排序/过滤序叠加后无法定义稳定的父子关系
  （父节点被过滤掉时子节点该挂哪）。Tree 的搜索用的是自身既有的过滤路径，见 [Tree](tree.md)。
- 过滤是**包含匹配**（大小写不敏感），不做分词、不做正则；需要更复杂的判据请在业务侧先筛好再灌 `data`。
:::

门禁测试（`list::tests`）：`proxy_stays_identity_until_asked_and_releases_the_table`、
`sort_by_maps_view_rows_without_touching_the_data`、`filter_narrows_rows_and_scroll_geometry_together`、
`sort_then_filter_keeps_sorted_order_inside_the_filtered_set`、
`click_reports_source_index_and_selection_follows_the_data_not_the_row`、`render_paints_rows_in_the_proxied_order`。

## 行拖拽重排（框架自动接管）

List 声明自己为**同源默认落点**，因此 DSL 只需一行 `draggable: true`（不必写 `drop-target`，也不必写 `@drop` 回写代码）
即可获得完整的行拖拽换序体验：

| 阶段 | 行为 |
|------|------|
| 起拖 | 在行上按下并移动超过 4px 阈值 → 派发 `@dragstart`，光标处挂该行内容的幽灵影像 |
| 拖动 | 插入线跟随光标（跨过行边界即换插入位），贴近容器上/下缘自动滚动；沿途派发 `@dragover`（`item_index`=插入位） |
| 松手 | 组件内按插入位换序并即时重绘；选中 / 悬停高亮跟着被拖行一起位移 |
| 回写 | 框架把同一步移动写回 `data` 绑定的模型字段，模型始终是权威源（窗口 resize 整树重建后仍是拖好的序） |

`@drop` 照常派发（`source_index`=被拖行原索引、`item_index`=插入位、`item_data_any`=该行完整数据），
应用侧可继续监听做附加动作。拖回自己的紧邻槽位视为「未换序」：数据不动、不回写模型，但 `@drop` 仍发。

::: warning 模型回写的前提
`data: {{field}}` 里的 `field` 必须是视图结构体的 `Vec<T>` 字段——`#[view]` 宏只为 `Vec<T>` 生成回写臂
（单值字段、Select 的选项字段都拿不到回写，框架只改视图内顺序，下一次数据同步会把序拽回去）。
:::

跨组件拖放（把 List 行拖往别的 `drop-target` 组件）不会被自动接管，落点语义仍全权交应用侧 `@drop` 回调。

## 键盘 / 无障碍

- **焦点**：`List` 在可聚焦白名单内，`Tab`/`Shift-Tab` 可遍历到、由注册表画通用焦点环；逐件 `focusable: false` 可退出遍历。
  行选择的方向键/回车等仍由 List 自身既有逻辑承担。
- **无障碍**：默认 `role=list`；行项级语义未展开（超出无障碍最小集）。可写 `accessible-name`/`accessible-role`/`accessible-hidden`。
  见 [键盘焦点导航](focus_navigation.md)・[无障碍](accessibility.md)。

## 命令式行集跨整树重建存活

经 `with_widget_by_id::<List, _>(id, |l| l.set_data(rows))`（或 `set_data_boxed`）灌入的行只活在组件实例里：
DSL 没写 `data:` 绑定、模型里也没这份集合。整树重建（resize / DPI / 热重载，以及**动态建窗与原地导航
在 `on_create` 之后的二次构建**）后新实例 `data` 为空 ⇒ **列表整块空白**（只剩 `empty-text` 提示）。

现在 List 经 的运行期态自述钩子搬这份行集，口径与 [Table](table.md#命令式行集跨整树重建存活) 一致：

- **只搬行集，不搬选中 / 悬停 / 待提交点击**：它们按行下标存，而上一节「行数变化即作废」是既有口径，
  搬过去反而会把高亮串到别的行（回注走 `set_data_boxed`，行数变化时自然清掉这些态）。
- **认领判据**：`data` 无 `{{}}` 绑定且非空；绑定列表归模型所有，重建路径会从 `view_ref` 重读推下来。
- **回注守卫**：仅当新实例仍无行时才回灌（本钩子跑在数据 RE-SYNC 与绑定重放之后，模型新行优先）。

门禁测试（`list::tests`）：`imperative_rows_survive_rebuild`、`bound_rows_are_left_to_the_model`、
`empty_list_hands_over_nothing`。

## 在浮层宿主里点行也能提交

List 的行点击是**抬起提交**语义（与触屏滚动不误触同源）：按下只写 `pending_press`（`list.rs` 里
`handle_mouse_pressed`），真正把选中落下、把 `@click` 派发出去的是抬起之后由 `app.rs` 在独立
`MouseClickEvent` 里调 `WidgetRegistry::commit_pending_list_clicks` 那条提交泵。旧写法只遍历
`self.widgets` 顶层 + ScrollView 一层 ⇒ **Dialog / Drawer / Tab 内容子件里的 List 画得出来、
点下去什么都不发生**（选中不落、`@click` 不派发、也不报错），同一形状在 `GridView` 侧同样存在。

修复后把这条补齐：`commit_pending_list_clicks` 与 `reset_all_list_pending` 两条泵都改为**按
`Widget::host_content_children` 钩子下钻**——凡实现了该钩子的顶层件都吃这一趟。判据与
集合回灌穿透浮层、 子件 `@click` 按 id 直查、 浮层 Overlay 回收属同一族：
**登记全了、出口就不能只认主表**。新增浮层宿主只需覆写 `host_content_children`，本泵自动生效，
无需再改 core。

覆盖清单与例外：

| 宿主 | 覆盖？ | 说明 |
|---|---|---|
| Dialog | ✅ | `dialog.rs` 覆写 `host_content_children` |
| Drawer | ✅ | `drawer.rs` 覆写 `host_content_children` |
| Tab | ✅ | `tab.rs` 覆写；页在滚动态（`pane_scroll != 0`）时宿主自述交空表，本泵退回旧链路 |
| ScrollView 内嵌 | ✅ | 沿既有 `ScrollView::commit_pending_list_clicks` 内层通道 |
| **FloatLayout** | ❌ | **未覆写 `host_content_children`** ⇒ 本轮不适用；若日后接入钩子即自动受益 |

Dirty 折算与 `end_host_scope` 同口径：子件 id 不在真实主表，加进 `dirty_widgets` 也画不出来
（无害但空转），提交泵改为置 `overlay_dirty = true`，让宿主 Overlay 那一层整体重绘，选中/悬停色
当帧落地。`GridView` 与 `List` 共用本泵，一并补齐。

> **tip**：若需 FloatLayout 承载候选列表并按行提交，请改走 Dialog 或 Drawer（两者已接入本泵），
> 或按 `host_content_children` 协议给 FloatLayout 补一份覆写；纯只读展示可继续用 FloatLayout。

门禁测试（`widget_trait::host_scope_content_tests`）：
`dialog_child_list_click_commits_on_release`、`drawer_child_gridview_click_commits_on_release`、
`reset_all_list_pending_clears_host_children_stale_pending`、
`pump_traverses_host_hook_not_hardcoded_widget_type`（最后一条钉「泵只按钩子走、不按类型硬编码」的
契约，自定义探针件即受益 ⇒ 未来新宿主只覆写钩子就自动接入）。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Table 表格](table.md)
- [Tree 树形控件](tree.md)
- [ScrollView 滚动容器](scrollview.md)

## 模型按需取数（2026-12-09）

宏视图的等高、无排序过滤 List 先按可视区复制 payload，屏外首次访问再取对应单行；脏字段未命中 data 绑定时不取数。轻量行句柄仍 O(n)，排序/过滤及变高测量保留全量快照。模型锁忙时未缓存的屏外读取可暂不可用，下次重试。
