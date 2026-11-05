# Table 表格

## 概述

表格（Table）用于展示多条结构类似的数据，可对数据进行排序、对比等操作。列由 `Column` 子节点声明，行数据由 Rust 模型字段绑定。

## 代码演示

### 基础表格

```qml
Table {
    width: match_parent
    height: 240px
    data: {{table_data}}      # 绑定 Vec<ZooTableData>
    Column { field: "name"  title: "Name" width: 150 }
    Column { field: "age"   title: "Age"  width: 80 }
    Column { field: "city"  title: "City" width: 200 }
}
```

```rust
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTableData {
    pub name: String,
    pub age: u32,
    pub city: String,
}
```

### 可编辑单元格

`Column` 上设置 `editable: true` 后，双击该列单元格即可进入编辑模式。

```qml
Column { field: "city" title: "City" width: 200 editable: true }
```

若希望整个表格的所有列都可编辑，直接在 `Table` 上设置 `editable: true`（等价于给每一列都加上 `editable: true`）。

```qml
Table {
    data: {{table_data}}
    editable: true
    Column { field: "name" title: "Name" width: 150 }
    Column { field: "age" title: "Age" width: 90 }
}
```

### 自定义行模板

需要复杂行布局时，使用 `TableRowLayout` 子模板（内部组件通过 `$字段` 取当前行数据）。

```qml
Table {
    data: {{table_data}}
    Column { field: "name" title: "Name" width: 150 }
    TableRowLayout {
        HLayout {
            height: 40px
            Label { text: $name }
            Button { text: "Edit" @click: "on_row_edit" }
        }
    }
}
```

### 下拉编辑

`editable: true` 配合 `options` 使该列编辑时以下拉枚举选择。

```qml
Table {
    data: {{staff_data}}
    :clicked { background-color: #ecf5ff; }
    Column { field: "name"  title: "姓名" width: 120 editable: true }
    Column { field: "state" title: "状态" width: 100 editable: true options: "在职,离职,休假" }
}
```

### 单元格合并（span-method）

需要合并单元格（跨行 `rowspan` / 跨列 `colspan`）时，用 `span-method` 指定一个**已注册的同步纯函数名**，其语义与 Element UI 的 `:span-method` 一致：逐格返回 `[rowspan, colspan]`，返回 `[0, 0]` 表示该格被上方/左侧的锚点覆盖。

`.ui` 中引用注册名：

```qml
Table {
    data: {{table_data}}
    span-method: "arraySpanMethod"
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

Rust 侧定义并注册该函数（参数经 `SpanArgs` 间接携带 `{ row, column, rowIndex, columnIndex }`，另附 `rows` 全量行与 `value_of(row, field)` 取值闭包以便按相邻值分组）：

```rust
use huiyu_gui_core::component::widget::table::{register_table_span_method, SpanArgs};

/// 横向合并（colspan）：偶数行把「姓名」列并入「年龄」列，被覆盖列返回 (0,0)
fn array_span_method(args: &SpanArgs) -> (usize, usize) {
    if args.row_index % 2 == 0 {
        if args.col_index == 0 { return (1, 2); }   // rowspan=1, colspan=2
        else if args.col_index == 1 { return (0, 0); }
    }
    (1, 1)
}

/// 纵向合并（rowspan）：把「城市」列中相邻同值的单元格合并为一格（同 Element UI objectSpanMethod）
fn city_span_method(args: &SpanArgs) -> (usize, usize) {
    if args.col_index != 2 { return (1, 1); }
    let cur = (args.value_of)(args.row_index, "city");
    // 与上一行同值 → 被上方锚点覆盖
    if args.row_index > 0 && (args.value_of)(args.row_index - 1, "city") == cur {
        return (0, 0);
    }
    // 向下统计连续同值行数作为 rowspan
    let mut span = 1;
    let mut i = args.row_index + 1;
    while i < args.rows.len() && (args.value_of)(i, "city") == cur { span += 1; i += 1; }
    (span, 1)
}

// 在视图 on_create（或应用 configure）里注册一次：
register_table_span_method("arraySpanMethod", array_span_method);
```

::: tip
- 只需在**锚点格**返回跨度；被覆盖格返回 `(0, 0)`（即便省略，实现也会依据锚点跨度自动判定覆盖）。
- 合并仅作用于默认列渲染模式（不使用 `TableRowLayout` 行模板时）。
- `value_of` 读取的是单元格当前显示值（含表内编辑覆盖），故双击把某格改成与邻格同值后会即时合并。
- 合并后的跨行/跨列单元格**同样支持双击内联编辑**：编辑框铺满整个合并区；点击被覆盖区域会归并到其锚点格再编辑。
:::

### 选择列（复选框）

设置 `selectable: true` 后，表格最左侧固定出现一列**复选框**（gutter，不随横向滚动）：每行一个可勾选框，表头为**全选框**（部分勾选时显示 indeterminate 短横线）。可用 `checkbox-width` 调整该列宽度。

```qml
Table {
    data: {{table_data}}
    selectable: true
    checkbox-width: 44px
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

- 点击行复选框切换该行勾选；点击表头复选框在全选 / 清空间切换。
- 复选框交互为纯视图内建行为，不派发 `@click`（不与行选中 / 排序 / 编辑冲突）。
- 读取勾选结果用运行时方法 `get_checked_keys()`（返回 `Vec<String>`，元素为被勾选行的 `#[key]`）或 `checked_row_indices()`（返回行下标）。
- 与 `span-method`、`editable` 可共存：选择列 gutter 会一并计入列宽自适应与横向滚动范围。

### 横向滚动与锁定列

列宽合计超出 `Table` 自身宽度时，条带底缘**自动叠加**一条横向滚动条（不占用额外行高），表头随单元格同步平移；行高不足以容纳全部数据行时，右缘同样叠加纵向滚动条。

```qml
Table {
    width: match_parent
    height: 240px
    data: {{wide_data}}
    // 姓名钉在左缘、状态钉在右缘，中间各列随滚动条平移
    Column { field: "name" title: "姓名" width: 120 fixed: "left" }
    Column { field: "email" title: "邮箱" width: 200 }
    Column { field: "status" title: "状态" width: 100 fixed: "right" }
}
```

::: warning
`Table` 宽度请写 `match_parent`，不要写成固定像素。它自身已处理列溢出，若又被包在 `ScrollView` 内且表宽超出外层视口，
会同时出现**外层容器横条 + 表格横条**两条，而表格那条的一部分被外层裁掉——观感就是“横向滚动条拖不动 / 不好使”。
:::

滚动条交互（横纵两轴一致）：

- **拖滑块**平移内容；**点轨道空白处**滑块中心直接跳到光标处，随后继续拖动即接力（命中带为整条轨道，不必精确点中 6px 细条）。
- 触控板**横向手势**（以及鼠标滚轮的横向增量 `delta_x`）可直接推动表格横向滚动；纵向滚轮仍用于滚动数据行，两轴互不干扰。
- 颜色取主题键 `list_scrollbar_color`（与 List / Tree / Select / Tab 共用）。
- 轨道横向跨度为**中部可滚视口**：选择列 gutter 与左右锁定列不参与，锁定列永远贴合表格左右缘。
- 滚动位置（纵、横两轴）在**整树重建（窗口最大化 / resize / 热重载）后仍保留**：重建前采集 `(id, 纵向偏移, 横向偏移)`、数据回填后按新表宽重算的 `max_scroll_x()` 钳制回注（`restore_scroll_offset_x`）。
- **翻页 / 筛选 / 换数据源后纵向回顶**：`data:` 整体换绑时，若新行集的 `#[key]` 序列与当前不同，纵向偏移自动复位到首行、横向按当前列宽钳制；
  若 key 序列一致（点击、`UpdateRegion` 等把同一批行重推一遍），则原地保留滚动位置，不打断正在看的那一段。
- **表高 / 行高 / 表头高变化后偏移自动钳进新范围**：拉高表体、改行高后旧偏移不会把表体顶成空白；
  需要无条件回顶时显式调 `scroll_to_top()`。

::: warning
声明了 `fixed` 列时，表头与数据行走「三分带」渲染（左锁带 / 可滚带 / 右锁带），可滚带需裁剪到中部视口：
此时列自定义单元格子件模板（`Column` 内的 `Image` / `Label` / `Button`）与 `span-method` **不生效**。
:::

## 高度自适应（`height: wrap_content`）

Table 自带滚动，默认按 DSL 给定的固定高度呈现固定视口。把 `height` 写成 `wrap_content` 后，
表高改为**贴合内容**：

```
Table {
    width: match_parent
    height: wrap_content
    row-height: 44px
    data: {{rows}}
    Column { field: "name" title: "姓名" width: 150 }
}
```

- 表高 = 表头高（`header-height`，默认 30）+ 行数 × 行高（`row-height`，默认 30）。
- 行数取**实际回填的数据**：`data:` 绑定回推后由框架写回并重新量一次，**无需手工声明条数**；
  数据增删后表高同步变化。
- 数据不够一页时表高收缩到最后一行下缘 —— 既不出现纵向滚动条，也不在底部留白，
  外层 `VLayout` / `ScrollView` 跟着收紧。行数超过高度时才出现纵向滚动条。
- 需要固定视口（分页、巨量数据）时照旧写具体像素（如 `height: 240px`）即可，固定高度不受行数影响。
- `width: wrap_content` 时表宽取各 `Column` 声明宽之和（无 `Column` 时退回 200）；
  因表宽还会参与列宽自适应与横向滚动，一般仍建议写 `match_parent`。

::: tip 固定高度 vs 自适应
自适应高度适合「一页展示完的小表」；数据量不可控（几百上千行）时用固定高度 + 滚动条，
否则整页会被表格拽得太高（外层滚动要拖很久才到底）。
:::

## Table Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| data | 行数据（绑定 `Vec<T>`，T 需 `#[derive(FieldAccessor)]`） | — | — | — |
| height | 表高；写 `wrap_content` 则按「表头 + 行数 × 行高」贴合内容（见「高度自适应」） | number (px) / `wrap_content` | — | — |
| row-height | 数据行行高 | number (px) | — | — |
| header-height | 表头行高 | number (px) | — | — |
| span-method | 单元格合并计算函数的注册名（见下「单元格合并」），为字符串 | string | 已注册名字 | — |
| background-color | 背景色 | string | 颜色值 | — |
| border-width | 边框宽度；未设置 `border-width`/`border-color` 时，表格默认不绘制外框线、表头底线及列分隔线（获得焦点时仍会显示焦点描边） | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| hover-bg-color | 行悬停背景色 | string | 颜色值 | 主题色 |
| :clicked 块 | 选中（锁定）行背景（`background-color`） | — | 颜色值 | 主题色 |
| stripe | 斑马纹（隔行底纹）开关：`true` 时 0-based 奇数下标行（视觉第 2/4/… 行）铺条纹底色；优先级低于悬停/选中、高于 `background-color` | boolean | true / false | false |
| stripe-bg-color | 斑马纹行背景色（支持 `linear-gradient(...)`）；未设置时按主题表面色自动取一暗/一亮档，保证浅/深色主题下都可见 | string | 颜色值 | 主题自适应 |
| editable | 是否让所有列变为可编辑 | boolean | true / false | false |
| selectable | 是否显示最左侧复选框选择列（行勾选 + 表头全选） | boolean | true / false | false |
| checkbox-width | 选择列宽度（`selectable` 为 true 时生效） | number (px) | — | 40 |
| scroll-easing | 滚动渐进（缓动）曲线开关：滚轮/触屏逐格输入补间追及到位（纵、横双轴共用） | string | `on` / `off` | `on` |
| scroll-inertia | 惯性（fling）开关：连续滚动松手后按末速度指数衰减滑行（纵、横双轴共用） | string | `on` / `off` | `on` |

## Column Attributes（子节点）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| field | 对应数据字段名（缺失时回退 label） | string | — | — |
| title | 列标题（缺失时回退 header） | string | — | — |
| width | 列宽 | number (px) | — | 100 |
| editable | 单元格是否可编辑 | boolean | true / false | false |
| options | 列级下拉枚举选项（编辑时以下拉形式选择），逗号分隔字符串 | string | `"在职,离职,休假"` | — |
| fixed | 锁定该列于表格左/右缘，不随横向滚动条移动（见「横向滚动与锁定列」） | string | `"left"` / `"right"` / 不写 | — |

## Table Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击某一行时（行级） | `event.item_index` = 行号；`event.item_data` = 该行 `#[key]` 值；`event.item_data_any` 可 downcast 为行数据结构体 |
| 行模板内组件的 @click | 行内交互组件（带 handler）被点击时 | 额外派发一个 @click，`event.value` = 子组件 handler 名，并携带同样的 `item_index` / `item_data` |

::: tip
行级 @click 与行内组件 @click 复用同一事件类型，回调中通过 `event.value`（子组件 handler 名）与 `event.item_index` 区分处理。
:::

## 运行时方法（命令式）

经 `WidgetRegistry` 向下转型为 `Table` 后可调用：

| 方法 | 说明 |
|------|------|
| `set_data(Vec<T>)` / `set_data_any(..)` / `clear_data()` | 运行时替换 / 清空行数据 |
| `add_column(field, title, width)` / `add_column_full(..)` | 动态追加列（含 editable/options） |
| `set_editable(bool)` | 运行期切换整表可编辑 |
| `set_row_height` / `set_header_height` | 调行高 / 表头高 |
| `get_row_count()` / `get_col_count()` / `get_columns()` | 读取行列信息 |
| `get_selected_key()` / `get_selected_display_value()` | 读取当前选中行 |
| `get_checked_keys()` / `checked_row_indices()` | 读取已勾选行的 `#[key]` 列表 / 行下标列表（需 `selectable`） |
| `is_row_checked(idx)` / `toggle_row_checked(idx)` / `toggle_all()` | 查询 / 切换单行勾选、全选切换 |
| `set_checked_rows(&[usize])` / `set_selectable(bool)` | 命令式设置勾选集合 / 开关选择列 |
| `scroll_by(delta_y)` / `scroll_x_by(delta_x) -> bool` | 命令式滚动：纵/横轴推进指定像素（钳制到可滚范围）；横向返回是否真的动了 |
| `scroll_to_offset(offset_y) -> bool` | 纵向跳转至**绝对像素偏移**（自动钳进 `[0, 最大可滚量]`，不能用负数表示到底） |
| `scroll_to_row(row) -> bool` | 纵向跳转使第 `row` 个**数据行**顶对齐可视区顶部（分组态下按数据行号换算到槽位） |
| `scroll_row_into_view(row) -> bool` | 仅在目标行**未完整可见**时才滚动，已完整可见则不动 |
| `scroll_to_top() -> bool` / `scroll_to_bottom() -> bool` | 跳回顶部 / 滑到底部（底部按可滚上限钳制） |
| `scroll_to_offset_x(offset_x) -> bool` | 横向跳转至绝对像素偏移（钳进 `[0, 最大可滚量]`） |
| `scroll_column_into_view(col) -> bool` | 把第 `col` 列滚入中部可滚视口；锁定列与越界下标不动作 |

上述 `scroll_to_*` 返回值统一为「本次是否产生位移或已启动追及动画」——与渐进曲线语义保持一致：
开着 `scroll-easing` 时是逐帧追及到位（并非一帧硬跳），重复请求同一目标不会重复启动；
已在目标位置，或该方向无溢出时返回 `false`。

View 侧按 DSL `id` 命令式调用：先给 Table 写 `id:`，再按 id 寻址：

```
Table { id: "ac_scroll_table" height: 220px data: {{rows}} … }

// 回调内
global_api::with_widget_by_id::<Table, _>("ac_scroll_table", |t| {
    t.scroll_row_into_view(7);
});
```

## 滚动渐进与惯性

Table 自带的纵向与横向滚动（鼠标滚轮 / Android 触屏拖动合成的滚轮增量）默认接入与
[ScrollView](scrollview.md) 同一套滚动动画状态机（FOLLOW 追及 + fling 惯性），双轴共用同一对开关：

| 交互 | 行为 | 受控开关 |
|------|------|----------|
| 滚轮逐格 / 触屏拖动 | 增量先汇入动画目标，再沿指数平滑曲线追及到位 | `scroll-easing` |
| 连续滚动后松手 | 采样末速度做惯性滑行，按指数衰减自然停下（撞边不反弹） | `scroll-inertia` |
| 拖拽滚动条滑块（纵/横） | 1:1 直接落位，期间取消并吞弃滚动动画（防叠加 2 倍速） | — |

`scroll-easing: "off"` 与 `scroll-inertia: "off"` 同时关闭时回到旧的「即时落位」行为（每格一步到位，无任何补间）。
嵌套在 ScrollView 内的 Table 共用宿主 `scroll-speed` 倍率，由宿主逐帧驱动其双轴滚动动画。

## 行拖拽重排（框架自动接管）

Table 同样声明自身为**同源默认落点**：只写一行 `draggable: true`（无需 `drop-target`、无需 `@drop` 回写代码）
即可拖动任意行换序——插入线只在表头以下的行区给出，幽灵影像为被拖行内容，贴近上/下缘自动滚动。

重排时按下标存储的状态全部跟着行走（同一移动映射位移）：选中行、悬停行、正在编辑的行、
已勾选行集、单元格编辑覆盖缓存、最近一次提交记录。松手后框架把同一步移动写回 `data: {{field}}` 的
`Vec<T>` 模型字段（回写前提同 [List 行拖拽重排](list.md)）。

::: warning 不接管的两种情况
- **排序已激活**（点过表头列排序）：行序由排序列决定，拖拽换序与排序语义互斥，故不改数据、
  仅照常派发 `@drop` 交应用侧处理。
- **跨组件拖放**（行拖往别的 `drop-target`）：落点语义全权归应用侧 `@drop` 回调。
:::

## 列头拖拽改列序（框架自动接管，M15·B3 前半）

同一个 `draggable: true` 也接了**列拖**：按住**表头列**拖动 = 改列序（行区拖动仍是行换序，两者靠起拖命中的区域自动分流）。

- 插入**竖线**跟随光标，给出相邻可滚列的落点预览；幽灵影像为该列表头标题。
- 只在**可滚列组**（`FixedColumn::None`）内重排；**左/右锁定列不参与**，拖不进也拖不出锁定区。
- 列内容按 `field` 取值，故改列序时**行数据不动**；排序列、选中列、编辑列、悬停列等按位跟着列走。
- 列序变更属结构变化（`Restructured`），**不回写行模型**；若列定义由应用侧数据驱动，请在 `@drop` 里按
  `source_index`（源列）/ `item_index`（落点列）同步自身列模型。

::: tip 与行拖互不干扰
表头带（`y ≤ 表头下缘`）的按下才会起拖列；行区按下依旧走行换序。单列或同位（释放点未产生有效位移）不介入。
:::

## 行拖到表头 = 按列分组（框架自动接管，M15·B3 后半）

同一个 `draggable: true` 还接了**分组**：把任意**数据行**拖到**可滚组列表头带**上松手 = 按该列分组；
再拖到**同一列**表头 = 解除分组（悬停期间目标列表头会点亮预览，锁定列/gutter 区不响应）。

- **分桶规则**：按分组列单元格文本升序分桶（与点表头排序同口径），键相等保持原行序；
  每组前插一条整宽**分组带行**（`▾/▸ 分组键（成员数）`），点击带行折叠/展开该组。
- **分组态下**：行拖到身体区不再换序（跨组拖序语义不明，交应用侧 `@drop`）；插入线隐藏；
  `span-method` 合并不生效（合并锚点几何假定槽位=数据序，与带行冲突）；选中/勾选/编辑/事件
  里的行索引**始终按数据行号报出**（分组带行不参与），应侧回调无需感知分组存在。
- 分组属组件内部结构变化（`Restructured`），**不回写绑定模型**；数据换绑/排序后分组保留并
  按新数据重新分桶；分组列越界（列被删/改序后失效）自动回落未分组。
- 命令式入口：`set_group_column(Some(i)/None)` 与 `group_column()`（与拖拽同一语义通道）。

::: tip 与列拖互不干扰
分组由**行区按下**起拖、落在**表头带**；列拖则相反（表头按下起拖）。同为表头带按下时靠
`drag_col_source`（按下时刻命中的区域）分流，不会串态。表头带释放此前是「插到第 0 行」，
现按分组语义优先：命中可滚列即分组/解除，未命中列（gutter 区）仍落回行重排。
:::

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [List 列表](list.md)
- [Tree 树形控件](tree.md)
