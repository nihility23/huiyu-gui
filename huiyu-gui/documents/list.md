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

## 空数据（empty-text / demo-when-empty）

M53·H13（advice §19）。**空数据默认画 0 行**，与 Table / Tree 的空态口径一致：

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

## 键盘 / 无障碍（M33）

- **焦点**：`List` 在可聚焦白名单内，`Tab`/`Shift-Tab` 可遍历到、由注册表画通用焦点环；逐件 `focusable: false` 可退出遍历。
  行选择的方向键/回车等仍由 List 自身既有逻辑承担。
- **无障碍**：默认 `role=list`；行项级语义未展开（超出 M33 最小集）。可写 `accessible-name`/`accessible-role`/`accessible-hidden`。
  见 [键盘焦点导航](focus_navigation.md)・[无障碍](accessibility.md)。

## 命令式行集跨整树重建存活（M69·H29）

经 `with_widget_by_id::<List, _>(id, |l| l.set_data(rows))`（或 `set_data_boxed`）灌入的行只活在组件实例里：
DSL 没写 `data:` 绑定、模型里也没这份集合。整树重建（resize / DPI / 热重载，以及**动态建窗与原地导航
在 `on_create` 之后的二次构建**）后新实例 `data` 为空 ⇒ **列表整块空白**（只剩 `empty-text` 提示）。

现在 List 经 M41·R1 的运行期态自述钩子搬这份行集，口径与 [Table](table.md#命令式行集跨整树重建存活m69h29) 一致：

- **只搬行集，不搬选中 / 悬停 / 待提交点击**：它们按行下标存，而上一节「行数变化即作废」是既有口径，
  搬过去反而会把高亮串到别的行（回注走 `set_data_boxed`，行数变化时自然清掉这些态）。
- **认领判据**：`data` 无 `{{}}` 绑定且非空；绑定列表归模型所有，重建路径会从 `view_ref` 重读推下来。
- **回注守卫**：仅当新实例仍无行时才回灌（本钩子跑在数据 RE-SYNC 与绑定重放之后，模型新行优先）。

门禁测试（`list::tests`）：`imperative_rows_survive_rebuild`、`bound_rows_are_left_to_the_model`、
`empty_list_hands_over_nothing`。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Table 表格](table.md)
- [Tree 树形控件](tree.md)
- [ScrollView 滚动容器](scrollview.md)
