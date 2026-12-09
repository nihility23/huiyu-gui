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

### 边框与行列线的分族配置

表格的线一共**六族**，各自有独立的开关 / 颜色 / 宽度，可任意组合：

| 族 | 覆盖哪些线 | 开关 | 颜色 | 宽度 | 未写 DSL 时的默认 |
|----|------------|------|------|------|-------------------|
| 外框 | 周圈四条边 | `border` | `border-color` | `border-width` | 关（配过色或宽即开；获得焦点时开） |
| 表体行线 | 相邻数据行之间、末行底缘 | `row-line` | `row-line-color` | `row-line-width` | 开关默认开，但需有「画线意图」才落笔 |
| 表体列线 | 数据区各列右缘 + 末行以下补齐段 | `column-line` | `column-line-color` | `column-line-width` | 关 |
| 表头行线 | 表头底线、多级表头层间线、表头合并格底缘 | `header-row-line` | `header-row-line-color` | `header-row-line-width` | 继承表体行线 |
| 表头列线 | 表头各层格右缘竖线（含合并格右缘） | `header-column-line` | `header-column-line-color` | `header-column-line-width` | 继承表体列线 |
| 锁定带边界线 | 左锁带右缘 / 右锁带左缘各一条，表头表体贯穿 | `fixed-column-line` | `fixed-column-line-color` | `fixed-column-line-width` | 关（配了也不继承表级边框意图，只认本族开关） |

**画线意图**：一个属性都不写时六族全部不画（旧行为，零回归）；意图由两种方式点亮：

- **表级**：写了 `border-color` / `border-width`，或 `border: true`，或表格获得焦点 → 前五族按各自默认开关整体开（外框一圈 + 表体横线 + 表头线；表体列线仍默认关）。**锁定带边界线例外**：只认自己的 `fixed-column-line: true`，不受表级意图点亮。
- **族级**：显式写过该族的开关（如 `column-line: true`），或配过该族的颜色/宽度 → **只有这一族**画，不必再配 `border-color`（锁定带边界线仍需显式开关，见下）。

表头两族被单独配置过（开关 / 色 / 宽任一）时按自己的开关判定；完全没碰过表头族时，开关与意图都**整体继承表体同族** —— 否则只写 `column-line: true` 会让竖线在表头与表体之间断开。

颜色回退链：族专属色 →（表头族先继承表体同族色）→ 表级 `border-color` → 主题 `border_color`；宽度回退链：族专属宽 →（表头族先继承表体同族宽）→ 1。

```qml
Table {
    data: {{wide_data}}
    border: false                                   # 只关外框，内线不受牵连
    row-line: true    row-line-color: #e4e7ed
    column-line: true column-line-color: #e4e7ed  column-line-width: 2px
    header-row-line: true  header-row-line-color: #c0c4cc  header-row-line-width: 2px
    header-column-line: false                      # 表头不要竖线（与表体不同观感）
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

常用组合：

| 需求 | 写法 |
|------|------|
| 整圈框 + 全网格 | `border-color: #dcdfe6` + `column-line: true` |
| 只要横线，不要外框与竖线 | `border: false` + `row-line: true` |
| 只要竖线（表头表体贯穿） | `border: false` + `column-line: true` |
| 表头要竖线、表体不要 | `border-color: #dcdfe6` + `column-line: false` + `header-column-line: true` |
| 锁定列与滚动区之间画一条**固定**分界线（不随横滚） | `fixed-column-line: true`（左锁带右缘 / 右锁带左缘各一条，表头表体贯穿） |
| 外框浅、内线深（旧口径做不到） | `border-color: #ebeef5` + `row-line-color: #dcdfe6` + `column-line-color: #dcdfe6` |
| 一条线都不画 | 什么都不写（或 `border: false` 且不点名任何一族） |

### 锁定带边界线（fixed-column-line）

普通列线（`column-line`）画在**每一列的右缘**，跟随所属列；可滚列横向滚动时它的列线也跟着平移，所以“锁定列与滚动区之间那条线”会随滚动跑，视觉上不像固定分界。`fixed-column-line` 专门解决这一点：

- 只在**左锁带右缘**（gutter + 左锁列总宽）与**右锁带左缘**（表右缘 - 右锁列总宽）各画一条竖线，位置取固定几何、**不含横向滚动偏移**，横滚时纹丝不动；表头 + 表体整高贯穿。
- 哪一侧没有锁定列就不画那一条；两侧都锁则两条都画。
- **默认关闭**，写 `fixed-column-line: true` 才画（配颜色/宽度不自动开启，须显式给开关）；颜色/宽度未写时继承 `column-line-color` → `border-color` → 主题色、宽度继承 `column-line-width` → 1。

```qml
Table {
    data: {{wide_data}}
    fixed-column-line: true
    fixed-column-line-color: #dcdfe6
    Column { field: "name"   title: "姓名" width: 120 fixed: "left" }
    Column { field: "email"  title: "邮箱" width: 220 }
    Column { field: "status" title: "状态" width: 100 fixed: "right" }
}
```

::: tip
- `border` 也支持简写 `border: 1px solid #ccc`（同 [Tree](tree.md)）：仅在**未显式写过** `border-width` / `border-color` 单值时回填两者，并视为要画外框。
- 关掉某一族只是不画线，**不影响行高/列宽等几何**，表体照旧按 `row-height` 排。
- 数据不满一屏时，表体列线仍会补齐到表底（末行以下那段空白也画），不会中途断掉。
:::

### 斑马纹（stripe）

`stripe: true` 开启隔行底纹：0-based 奇数下标行（视觉第 2/4/… 行）铺条纹色，`stripe-bg-color` 可自定义。

```qml
Table {
    data: {{wide_data}}
    stripe: true
    stripe-bg-color: #f7f9fc     # 不写则按主题自动取档
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

绘制优先级：**选中行 > 悬停行 > 行样式（row-style） > 斑马纹 > 表级 `background-color`**。

### 单行自定义样式（row-style）

需要按行内容给背景/文字上色时，用 `row-style` 指定一个**已注册的回调名**（每行一次，返回该行的覆盖样式或 `None` 表示沿用默认）。

`.ui` 中引用注册名：

```qml
Table {
    data: {{wide_data}}
    row-style: "acRowStyle"
    stripe: true
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "status" title: "状态" width: 140 }
}
```

Rust 侧定义并注册（`RowStyleArgs` 携带当前行与行下标，`TableRowStyle` 只含背景色与文字色两项）：

```rust
use huiyu_gui_core::component::widget::table::{
    register_table_row_style, RowStyleArgs, TableRowStyle,
};

/// 「离职」行标红，「休假」行标橙，其余行返回 None（沿用斑马纹 / 默认色）
fn ac_row_style(args: &RowStyleArgs) -> Option<TableRowStyle> {
    match args.row.get_value("status").as_deref() {
        Some("离职") => Some(TableRowStyle::new(Some("#fef0f0"), Some("#c45656"))),
        Some("休假") => Some(TableRowStyle::new(Some("#fdf6ec"), Some("#b88230"))),
        _ => None,
    }
}

// 在视图 on_create（或应用 configure）里登记一次：
register_table_row_style("acRowStyle", ac_row_style);
```

::: tip
- 回调按**可见行下标**逐行调用，滚动时每帧都会重算，不必手动标脏。
- 只支持背景色与文字色；选中/悬停态仍以交互态颜色为准（选中行强制主题前景色）。
- 与 `span-method` 合并单元格共存：合并区按锚点行的行号取样式。
- 只是想把某几行固定染个色、不想写回调？看下一节[单行颜色直写](#单行颜色直写row-bg-color--row-text-color)。
:::

### 单行颜色直写（row-bg-color / row-text-color）

给「某一行」配背景色与文字色，不必注册回调，DSL 里直接写行号：

```qml
Table {
    data: {{wide_data}}
    stripe: true
    row-bg-color:   "2=#FFF7E6, u1004=#F0F9EB"   # 选择子 = 可见行下标 或 行 key()
    row-text-color: "2=#B88230"
    Column { field: "name"   title: "姓名" width: 150 }
    Column { field: "status" title: "状态" width: 140 }
}
```

- 选择子既可是**可见行下标**（`"2"` = 第三行，树形/分组态按展开后的槽位序），也可是行的 `key()`（如主键 `u1004`）；同一行两者都命中时以 **key** 为准（行换序后 key 跟着数据走，下标则指着位置）。
- 串内以 `,` `;` 或空格分隔条目，`=` 或 `:` 分隔选择子与颜色。值里带逗号的（`linear-gradient(...)`）会被项分隔符拆碎，那种需求走 `row-style` 回调。
- 与 `row-style` 回调**并存时逐字段合并**：回调已给出的字段保持优先（回调能看完整表再决定），回调没给的字段由直写补齐；回调不命中的行仍按直写表上色。
- 优先级不变：**选中 > 悬停 > 单行样式 > 斑马纹 > 表级 `background-color`**。
- 命令式：`set_row_bg_color("2", Some("#FFF7E6"))` / `set_row_text_color(..)` / `clear_row_colors()`；颜色传 `None` 即撤销该行。
- 排序、行拖换序、分组重建后直写表按 key 命中的仍跟着数据走；回调结果缓存同步作废，不会把上一轮那行的旧底色画到新行上。

### 列宽控制与拖拽调宽

列宽由 `Column` 的 `width` 给定，并可加约束与开关：

| 属性 | 说明 | 默认值 |
|------|------|--------|
| `width` | 列宽 | 100 |
| `min-width` | 拖拽/自适应时的最小宽度 | 40 |
| `max-width` | 拖拽/自适应时的最大宽度（不写即无上限） | — |
| `resizable` | 该列是否允许拖拽调宽 | 跟随表级 `column-resizable`（默认 true） |

```qml
Table {
    data: {{wide_data}}
    column-resizable: true        # 表级总开关，写 false 则所有列都禁拖
    Column { field: "name"   title: "姓名（可拖 100~220）" width: 150 min-width: 100 max-width: 220 }
    Column { field: "age"    title: "年龄（不可拖）"       width: 110 min-width: 80  resizable: false }
    Column { field: "email"  title: "邮箱（≥120）"         width: 200 min-width: 120 }
}
```

- 热区在**表头列右缘 ±3.5px**：悬停时光标变为左右双向箭头（`ColResize`），按下拖动即改宽，宽度钳在 `[min-width, max-width]`。
- 可滚列与**左锁定列**（`fixed: "left"`）均可调宽；右锁定列贴右缘、向外拖会被容器裁掉，故不参与。
- `min-width` / `max-width` 同时约束**列宽自适应**：列总宽不足表宽时按比例拉伸，同样不会突破上下限。
- 拖拽调宽只改组件内部的列宽状态（不回写 `data:` 行模型、不派发 `@drop`）；要持久化列宽请自行读 `get_columns()` 保存。
- 表头带右缘热区优先于「列拖改序 / 行拖分组」：命中热区时不起拖列。

#### `width` 是比例，不是最终像素（列宽自适应规则）

解析完列后框架调一次 `balance_column_widths(表宽)`，规则如下：

| 条件 | 行为 |
|------|------|
| 各列 `width` 之和 **< 可用宽** | 按比例 `scale = 可用宽 / 声明总宽` **等比放大每一列**，放大后逐列再钳进 `[min-width, max-width]` |
| 各列 `width` 之和 **≥ 可用宽** | **完全不拉伸**，保持声明值，溢出部分转为横向滚动范围 |
| 启用 `selectable` | 可用宽 = 表宽 - `checkbox-width`（选择列 gutter），且**首列起点右移一个 gutter** —— 算命中点时两处都要带上 |

- 富余宽度是**均摊给所有列**的，**不是**补给最后一列；所以「最后一列自动撑满」这种预期在这里不成立。
- 只有**一轮**分摊：某列被 `max-width` 夹住后，它吃不下的那段**不会**二次分给别的列，表右侧可能留有空白（当前口径）。
- 结论：按 DSL 字面 `width` 累加出来的列起点与屏幕上的位置**通常不相等**。要拿真实几何请用下一节的只读查询入口，或在 TEXT 级日志里看 `Table[<id>] 列宽自适应:` 那一行（含 `scale` 与拉伸后的各列实际宽度）。

### 超长文本省略与悬浮显示全文

默认列渲染（未使用 `TableRowLayout` 行模板）自动处理溢出：文本宽于 `列宽 - 左右内边距` 时截断并以 `…` 结尾，**鼠标悬停该格**时在表格内浮层显示全文。

```qml
Table {
    data: {{wide_data}}
    Column { field: "email" title: "邮箱（超长，悬停看全文）" width: 200 min-width: 120 }
}
```

浮层几何**按内容实算**：

| 维度 | 口径 |
|------|------|
| 宽 | 「最长一行实测宽 + 左右内边距」，不超过表宽 |
| 高 | 按该宽度软换行后的**行数** × 行距（12px × 1.2）+ 上下内边距 |
| 落位 | 默认贴格下 → 放不下翻到格上 → 仍放不下就**钳进表体可视区**（宁可盖住本格，也不静默不弹） |
| 内容 | 浮层内**不再二次截断**；仅当行数超出可视高度时由 `…` 如实交代 |

::: tip
- 仅「**真的**看不全」的格子才弹浮层（行被 `max-lines` 砍掉，或某一段被宽度截断）；文字能放下时悬停无浮层。
- 浮层是表格自绘的（单元格不是独立组件，无法用 [Tooltip](tooltip.md) 按矩形命中），随悬停格移动，切行/移出即消失。
- 双击进入单元格编辑时浮层自动隐藏，避免压住编辑框。
- 列内自定义单元格模板（`Column` 里写 `Label`/`Button` 等）由模板自身决定是否省略。
:::

### 多行单元格（`max-lines`）

单元格纯文本**默认按单行渲染**：数据里的 `\n` 不会自然断行——只有**首个** `\n` 段会被画出来（并补 `…` 提示后面还有），
其余段落只在悬停浮层里按行展开。正文本来就按行存（如病例「诊断结果」每行一条结论）时，
声明 `max-lines` 即开启多行：

```qml
Table {
    data: {{case_rows}}
    max-lines: 2               # 最多画 2 行；行高自动抬到容得下的高度
    row-height: 30px           # 与 max-lines 取大：实际行高 = max(30, 2×15.6+4) ≈ 35.2
    Column { field: "name"      title: "姓名" width: 120 }
    Column { field: "diagnosis" title: "诊断结果" width: 260 }
}
```

- **只认硬换行**：按数据里的 `\n` 分段（CRLF 请业务侧先归一），**不**按列宽软折行——软折行会让行数随列宽、随不同屏宽跳动，行高与「到底看不全」也跟着跳。
- **逐段截断**：某一段自身仍超列宽时，只有那一段加 `…`（不再把整串当单行截）。
- **行数上限**：段数超过 `max-lines` 时砍尾，末行补 `…` 告诉用户「下面还有」；悬停浮层可看全文。
- **行高自动抬**：`row_height = max(现值, max-lines × 13 × 1.2 + 4)`，只向上抬不回落；未声明 `row-height` 时尤为省心。
- **零回归**：不写 `max-lines`（或写 `0`）时仍是「一格一行」——含 `\n` 的数据只画首段并补 `…`，
  后段由悬停浮层呈现（渲染层位图高度已按实际行数算，整串直发会溢出到下一行）；
  无 `\n` 的数据逐字等于改造前，存量 `.ui` 无需改动。
- **多行格不参与文本划选**（选区几何仍是单行口径），需要复制全文时用悬停浮层 / 业务侧自行实现；
- 运行期同口径：`set_attr("max-lines", "2")` 或 `Table::set_max_lines(2)`，改后下一帧生效。

::: warning 渲染层地雷已拔
多行文本必须**组件侧折行后逐行发 `Shape::Text`**：渲染层 `rasterize_text_bitmap` 的位图高度现已按实际行数算，但一个带 `\n` 的串单独交给一次 `Shape::Text` 时，行与行之间的落位仍由字体布局决定、
组件拿不到逐行坐标——不要指望它替你排版。
:::

### 多级表头

`Column` 内再嵌 `Column` 即成表头分组：外层只贡献分组标题，**叶子列**（不含 `Column` 子节点的那个）才绑定 `field`。

```qml
Table {
    data: {{wide_data}}
    header-height: 34px      # 注意：这里是**单层**高度
    Column { title: "基本信息"
        Column { title: "身份"
            Column { field: "name" title: "姓名" width: 130 min-width: 100 }
            Column { field: "age"  title: "年龄" width: 90  min-width: 60 resizable: false }
        }
        Column { field: "dept" title: "部门" width: 180 }
    }
    Column { title: "联系方式"
        Column { field: "phone" title: "电话" width: 200 }
        Column { field: "email" title: "邮箱" width: 260 }
    }
    Column { field: "status" title: "状态" width: 120 }
}
```

- **表头总高 = `header-height` × 层数**（上例三层 → 102px），故 `header-height` 可理解为「单层高度」。
- 相邻同前缀、且占同样层数的叶子列横向合并为一个分组格；链长不足层数时，缺的层由**叶子格**纵向补齐（上例「部门 / 电话 / 邮箱」跨下两层，只有一层的「状态」从上到下整格贯通）。
- 合并格的四边与层间线按合并后的实际边界绘制（右缘列线 + 底缘行线），不会因跨行跨列而少线；`column-line: true` 时竖线随合并格右缘走到底。
- 仅**叶子格**可点击排序（上层分组标题带点下去不排序）；短链列的叶子格从它贯通的第一层起就可点。列拖改序仍以叶子列为单位。
- 缩进只是视觉分组，行数据与 `field` 绑定方式与单层表头完全一致。

### 多级树形数据（tree）

行数据带子行时，开 `tree: true` 即把表格当树用（数据自带子行时组件也会自动进入树形模式）：首列绘制 `▾ / ▸` 箭头与层级缩进，按「展开集合」递归展平，行下标为**展开后的可见序**（与 Element UI 的 tree-table 一致）。

```qml
Table {
    data: {{tree_table_data}}
    tree: true
    expand-all: true          # 默认展开全部节点；不写则只显顶层
    row-height: 34px
    stripe: true
    Column { field: "name"  title: "组织"   width: 220 }
    Column { field: "owner" title: "负责人" width: 160 }
    Column { field: "count" title: "人数"   width: 100 resizable: false }
}
```

行类型只需**普通派生结构体**——声明 `children: Vec<Self>` 即可，`TableItemData` 由 `FieldAccessor` 的 blanket 实现兜底，其中 `children()` 会自动读取该字段：

```rust
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct OrgRow {
    pub name: String,
    pub owner: String,
    pub count: u32,
    pub children: Vec<OrgRow>,   // 空 vec 即叶子行
}
```

::: tip
- `children` 字段名即约定；若子行字段叫别的名字（如 `kids`），或需要临时拼装异构子行，就手写 `TableItemData` 并覆写 `children()`，再经 `Table::set_data_from_items` 绑定。
- `key()` 用于记住展开状态：无 `key`/`id` 字段时回退到 `display_value()`（默认取 `name`/`label`/`title`），故**兄弟节点名不要重复**，否则展开态会互相串联。
- `expand-all: true` 下用户仍可手动折叠某个节点（首次手动切换即物化为显式展开集合）。
- 折叠父节点会一并收起整棵子树；树形模式下行拖拽换序不接管（层级重排语义不明），仍派发 `@drop` 交应用侧。
- 树形 + `span-method` 合并、树形 + `fixed` 锁定列可共存，但首列的缩进/箭头只在默认列渲染模式绘制。
- 命令式：`expand_all_tree_rows()` / `collapse_all_tree_rows()` / `toggle_tree_row(row)` / `set_tree(bool)`。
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

### 当前行（selected-row）

「当前行」（高亮行）与上一节的「勾选」是两套独立状态。写 `selected-row: 1` 让表一出现就把第 2 行当当前行，
选中底色取自 `:clicked { background-color }`（不写则回退主题 `list_item_bg_selected`）：

```qml
Table {
    data: {{table_data}}
    selected-row: 1                       # 亦可写 selected-row: {{current_row}} 让当前行跟随模型
    :clicked { background-color: #ecf5ff; }
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

命令式改选与鼠标点击是**同一条渲染分支**，所以程序化选中的行天然有底色，业务不必再自己在行上铺一张选中条：

```rust
global_api::with_widget_by_id::<Table, _>("ac_table", |t| {
    t.set_selected_row(2);      // 越界下标忽略（与 List::set_selected_index 同语义）
    t.clear_selected_row();     // 取消当前行
});
```

- `selected-row: none`（以及空串）表示「无当前行」，与「不写」等价，但可用于**覆盖**绑定重放出来的旧值。
- **越界下标不画任何底色、也不丢意图**：绑定常抢在数据到达之前下发（构建期 `data` 还是空的），
  此时夹取或清空都会丢掉真实意图；行集到位后该下标自动命中。命令式入口因调用方已知行数，反之按越界忽略处理。
- 选中态在整树重建（resize / DPI 变化 / 热重载）后按行 `#[key]` 找回，见
  [命令式行集跨整树重建存活](#命令式行集跨整树重建存活m69h29)；`selected-row` 有 `{{}}` 绑定时归模型所有、不参与找回。
- 只想让当前行**滚动**进视口，另调 `scroll_row_into_view(row)`；`set_selected_row` 不改滚动位置。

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

- 表高 = 表头高（`header-height`，默认 30）+ 行数 × 行高（`row-height`，默认 30）+（行数 - 1）× 行间距（`row-gap`，默认 0）。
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
| height | 表高；写 `wrap_content` 则按「表头 + 行数 × 行高 +（行数 - 1）× 行间距」贴合内容（见「高度自适应」） | number (px) / `wrap_content` | — | — |
| row-height | 数据行行高 | number (px) | — | — |
| row-gap | 行间距：相邻两行之间额外留出的垂直空白（行高本身不变，末行之后不留，见「行间距」） | number (px) | — | 0 |
| header-height | 表头**单层**高度；多级表头时表头总高 = 本值 × 层数 | number (px) | — | 30 |
| span-method | 单元格合并计算函数的注册名（见下「单元格合并」），为字符串 | string | 已注册名字 | — |
| background-color | 背景色 | string | 颜色值 | — |
| border | 外框开关：`false` **只关**四周这一圈（行线/列线按各自配置照旧，不受牵连）；`true` 即便没写 `border-color`/`border-width` 也按主题色画一圈；亦支持简写 `1px solid #ccc`（仅在未显式写单值时回填两者） | boolean / string | true / false / 简写 | — |
| border-width | 外框宽度。写了它即表示「要画线」（外框 + 按默认开关该画的那几族）；外框在内容之后绘制，且与背景/裁剪区共用同一套像素对齐边界，小数坐标（比例布局、125%/150% DPI）下也不会被裁掉 1px | number (px) | — | — |
| border-color | 外框颜色；同时是各线族的**公共回退主色**（各族未配自己的 `*-color` 时继承它） | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| row-line | **表体**行分隔线开关（相邻数据行之间、末行底缘；不含表头那几条，见 `header-row-line`）。显式写过本开关即构成「要画这一族」的意图，不必再配 `border-color` | boolean | true / false | true（但无画线意图时不落笔） |
| row-line-color | 表体行线颜色；不写则沿用 `border-color`，两者都无则回退主题色 | string | 颜色值 | 继承 `border-color` |
| row-line-width | 表体行线宽度 | number (px) | — | 1 |
| column-line | **表体**竖向列线开关（数据区各列右缘 + 末行以下补齐段）。开启后表头同族未单独配置时一并开启，竖线从表头贯穿到表格底边——数据不满一屏时末行以下的空白区也画，不会中途断掉 | boolean | true / false | false |
| column-line-color | 表体列线颜色；不写则沿用 `border-color`，两者都无则回退主题色 | string | 颜色值 | 继承 `border-color` |
| column-line-width | 表体列线宽度 | number (px) | — | 1 |
| fixed-column-line | 锁定带边界线开关：在左锁带右缘 / 右锁带左缘各画一条**固定**竖线（表头表体贯穿），不随横向滚动；无对应锁带则不画。须显式 `true` 才开（配颜色/宽度不自动开启） | boolean | true / false | false |
| fixed-column-line-color | 锁定带边界线颜色；不写则继承 `column-line-color` → `border-color` → 主题色 | string | 颜色值 | 继承表体列线 |
| fixed-column-line-width | 锁定带边界线宽度；不写则继承 `column-line-width` → 1 | number (px) | — | 继承表体列线 |
| header-row-line | **表头**行线开关（表头底线 + 多级表头层间线 + 表头合并格底缘）；不写则继承 `row-line`，写了就与表体行线各行其是 | boolean | true / false | 继承 `row-line` |
| header-row-line-color | 表头行线颜色；不写则继承 `row-line-color` → `border-color` → 主题色 | string | 颜色值 | 继承表体行线 |
| header-row-line-width | 表头行线宽度；不写则继承 `row-line-width` → 1 | number (px) | — | 继承表体行线 |
| header-column-line | **表头**列线开关（表头各层格右缘竖线，含多级表头合并格右缘）；不写则继承 `column-line` | boolean | true / false | 继承 `column-line` |
| header-column-line-color | 表头列线颜色；不写则继承 `column-line-color` → `border-color` → 主题色 | string | 颜色值 | 继承表体列线 |
| header-column-line-width | 表头列线宽度；不写则继承 `column-line-width` → 1 | number (px) | — | 继承表体列线 |
| hover-bg-color | 行悬停背景色 | string | 颜色值 | 主题色 |
| :clicked 块 | 选中（锁定）行背景（`background-color`） | — | 颜色值 | 主题色 |
| selected-row | 当前（高亮）行下标；`none` / 空串显式清空。支持 `{{expr}}` 绑定（运行期经 `Widget::set_attr` 回填）；越界值一笔不画也不丢意图，行集到位后自动命中（见「当前行」） | number / string | ≥ 0 的整数 / `none` | — |
| stripe | 斑马纹（隔行底纹）开关：`true` 时 0-based 奇数下标行（视觉第 2/4/… 行）铺条纹底色；优先级低于悬停/选中、高于 `background-color` | boolean | true / false | false |
| stripe-bg-color | 斑马纹行背景色（支持 `linear-gradient(...)`）；未设置时按主题表面色自动取一暗/一亮档，保证浅/深色主题下都可见 | string | 颜色值 | 主题自适应 |
| row-style | 单行自定义样式回调的注册名（见「单行自定义样式」），每行返回背景/文字色或 `None` | string | 已注册名字 | — |
| row-bg-color | 单行背景色**直写**（免注册回调）：`"2=#FFF7E6, u1004=#F0F9EB"`，选择子为可见行下标或行 `key()`；与 `row-style` 回调逐字段合并（回调字段优先） | string | 选择子=颜色 列表 | — |
| row-text-color | 单行文字色直写，语义同 `row-bg-color` | string | 选择子=颜色 列表 | — |
| column-resizable | 表头列右缘拖拽调宽总开关；`false` 时所有列均不可拖（单列 `resizable` 仍可再关） | boolean | true / false | true |
| tree | 树形表格开关：行数据带子行时按展开集合递归展平，首列绘制箭头与缩进 | boolean | true / false | false |
| expand-all | 树形表格默认全展开（`tree: true` 时生效）；仍可手动折叠单个节点 | boolean | true / false | false |
| editable | 是否让所有列变为可编辑 | boolean | true / false | false |
| selectable | 是否显示最左侧复选框选择列（行勾选 + 表头全选） | boolean | true / false | false |
| checkbox-width | 选择列宽度（`selectable` 为 true 时生效） | number (px) | — | 40 |
| scroll-easing | 滚动渐进（缓动）曲线开关：滚轮/触屏逐格输入补间追及到位（纵、横双轴共用） | string | `on` / `off` | `on` |
| scroll-inertia | 惯性（fling）开关：连续滚动松手后按末速度指数衰减滑行（纵、横双轴共用） | string | `on` / `off` | `on` |
| elide | **单元格文本**超列宽时的省略号方向（与 Label 同源；`start`/`middle` 走统一实现，`end`/未写保留既有逐字回退加 `…`）；多行格（`max-lines > 0`）逐行生效 | string | start / middle / end / none | none |
| max-lines | 单元格最多绘制行数：`0` = 单行渲染（存量口径，含 `\n` 的数据只画首段、后段进浮层）；`> 0` = 按 `\n` 分段、最多这么多行，行高同步抬到容得下的高度（见[多行单元格](#多行单元格max-lines)） | number | ≥ 0 | 0 |

::: tip 边框与分隔线的一致性
- 六族线（外框 / 表体行线 / 表体列线 / 表头行线 / 表头列线 / 锁定带边界线）**各自独立开关与配色**，但默认观感仍是旧口径：什么都没配就一条都不画，配了 `border-color` 就是「外框一圈 + 网格」，不会出现「有横线没外框」或「外框浅灰内线深灰」（锁定带边界线需单独写 `fixed-column-line: true`）。
- 只要不想让某一族落笔，就得既没点它、也没点亮表级意图；一旦被点名（开关/色/宽任一）就只画它自己，不再要求同时配 `border-color`。
- 同族内颜色取自同一支画笔：`header-*-color` → `*-color` → `border-color` → 主题色，逐级回退；宽度同理（最终回退 1）。
- 外框在内容之后绘制，四条边不会被表头底色、行背景、分隔线盖掉；四边首尾相接，角上不留缝。
- 合并区（`span-method` 与多级表头合并格）的四边按合并后的实际边界绘制：右缘走列线那一族、底缘走行线那一族，不会因跨行跨列而少线。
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

## 行间距（row-gap）

```
Table { row-height: 34px row-gap: 8px row-line: true ... }
```

`row-gap` 只加宽**行与行之间的缝隙**，不改变行本身：

| 项目 | 口径 |
|------|------|
| 行高 / 行背景 / 单元格内容 / 行分隔线 | 仍是 `row-height`，不受 gap 影响（行内容垂直居中也不变） |
| 行步进 | 行高 + `row-gap`：渲染、悬停/命中、行拖拽插入线、边缘自动滚动、合并区高度全部按它推进 |
| 表体总高 | 槽位数 × 步进 - `row-gap`（含分组带行），末行之后不再补空白 |
| 滚动 | 可滚总量与滚动条比例按表体总高算；`scroll_to_row` / `scroll_row_into_view` 只需行体本身进视口 |
| 缝隙观感 | 露出表格底色（`background-color`，未配置时为表面色）。普通行底色同样回退这个颜色，所以**默认只看得出「行距变大」**；配 `stripe` / `row-bg-color` / `row-style` 让行底色区别于表底后（行背景只铺行高），缝隙才是一眼可见的分隔带 |

负值会被忽略（会让行互相压盖并破坏命中反算）。未写 `row-gap` 时行为与旧版完全一致。

## Column Attributes（子节点）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| field | 对应数据字段名（缺失时回退 label） | string | — | — |
| title | 列标题（缺失时回退 header） | string | — | — |
| width | 列宽 | number (px) | — | 100 |
| editable | 单元格是否可编辑 | boolean | true / false | false |
| options | 列级下拉枚举选项（编辑时以下拉形式选择），逗号分隔字符串 | string | `"在职,离职,休假"` | — |
| fixed | 锁定该列于表格左/右缘，不随横向滚动条移动（见「横向滚动与锁定列」） | string | `"left"` / `"right"` / 不写 | — |
| min-width | 列宽下限（拖拽/自适应均不可低于此值） | number (px) | — | 40 |
| max-width | 列宽上限（不写则无上限） | number (px) | — | — |
| resizable | 该列是否允许拖拽调宽 | boolean | true / false | 跟随表级 `column-resizable` |
| 嵌套 `Column` | `Column` 内再写 `Column` 即表头分组（多级表头）：外层只贡献分组标题，叶子列才绑定 `field` | — | — | — |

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
| `set_selected_row(usize)` / `clear_selected_row()` | 设置 / 取消当前（高亮）行：越界下标忽略、不自动滚动、不派发 `@click`；与鼠标点击走**同一条渲染分支**（详见「当前行」） |
| `get_checked_keys()` / `checked_row_indices()` | 读取已勾选行的 `#[key]` 列表 / 行下标列表（需 `selectable`） |
| `set_row_style(Some(name)/None)` / `set_columns_resizable(bool)` | 运行期切换行样式回调 / 列拖拽调宽总开关 |
| `set_row_bg_color(sel, Some(color)/None)` / `set_row_text_color(..)` / `clear_row_colors()` | 运行期直写单行背景/文字色（`sel` 为行下标或 `key()`）、清空全部单行覆盖 |
| 直接赋值 `show_border` / `show_row_line` / `show_column_line` / `header_row_line` 等 `pub` 字段 | 运行期改各线族的开关、颜色、宽度（与 DSL 同名属性同一条通道） |
| `set_tree(bool)` / `expand_all_tree_rows()` / `collapse_all_tree_rows()` / `toggle_tree_row(row)` | 树形模式开关、全部展开/折叠、切换单行展开态（返回是否真的切换了） |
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

## 列头拖拽改列序（框架自动接管， 前半）

同一个 `draggable: true` 也接了**列拖**：按住**表头列**拖动 = 改列序（行区拖动仍是行换序，两者靠起拖命中的区域自动分流）。

- 插入**竖线**跟随光标，给出相邻可滚列的落点预览；幽灵影像为该列表头标题。
- 只在**可滚列组**（`FixedColumn::None`）内重排；**左/右锁定列不参与**，拖不进也拖不出锁定区。
- 列内容按 `field` 取值，故改列序时**行数据不动**；排序列、选中列、编辑列、悬停列等按位跟着列走。
- 列序变更属结构变化（`Restructured`），**不回写行模型**；若列定义由应用侧数据驱动，请在 `@drop` 里按
  `source_index`（源列）/ `item_index`（落点列）同步自身列模型。

::: tip 与行拖互不干扰
表头带（`y ≤ 表头下缘`）的按下才会起拖列；行区按下依旧走行换序。单列或同位（释放点未产生有效位移）不介入。
:::

## 行拖到表头 = 按列分组（框架自动接管）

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

## 键盘 / 无障碍

- **焦点**：`Table` 在可聚焦白名单内，`Tab`/`Shift-Tab` 可遍历到、由注册表画通用焦点环；逐件 `focusable: false` 可退出遍历。
  单元格移动/编辑的方向键等仍由 Table 自身既有逻辑承担（本里程碑不接管）。
- **无障碍**：默认 `role=table`；行/单元格级语义未展开（超出无障碍最小集）。可写 `accessible-name`/`accessible-role`/`accessible-hidden`。
  见 [键盘焦点导航](focus_navigation.md)・[无障碍](accessibility.md)。

## 单元格几何查询（外部定位 / 调试取证）

Table 的单元格不是独立组件（默认列渲染直接画在表体上），所以**没有** `x`/`y`/`width` 这类可寻址属性。
要按行列拿到屏幕矩形，用 `global_api` 的三个只读入口（需给 Table 写 DSL `id:`）：

| 入口 | 返回 | 说明 |
|------|------|------|
| `table_cell_rect(id, row, col)` | `Option<TableCellRect>` | 某格的实际矩形；覆盖格回退到其锚点矩形 |
| `table_column_widths(id)` | `Option<Vec<f32>>` | 拉伸后**实际生效**的各列宽（顺序同 DSL，含锁定列） |
| `table_row_y(id, row)` | `Option<f32>` | 某数据行顶缘屏幕 y（含表头带高与纵向滚动偏移） |

`TableCellRect` 字段：`x` / `y` / `width` / `height`、`column_width`（锚点列宽）、`row_pitch`（行步进 = 行高 + `row-gap`）、
`anchor_row` / `anchor_col` / `row_span` / `col_span`（合并信息）、`covered`（本格是否被别的锚点覆盖）。

```rust
// 回调内：把一枚外部浮层对齐到第 3 行第 2 列
if let Some(c) = global_api::table_cell_rect("ac_table", 3, 2) {
    overlay.move_to(c.x, c.y + c.height);   // 挂在该格下方
}
```

::: tip 口径
- 这三个入口**只读**：不会把组件标脏、也不会逼出一帧重绘（区别于 `with_widget_by_id`，后者命中即标脏）。
- 取值与渲染链**同一批出口**（x 走锁定带 + 横向滚动，y 走表头带 + 行步进 + 纵向滚动，合并区尺寸与合并格绘制同式），
  所以查询结果就是画面上的位置；有专门的单测守着这条同源性。
- 返回 `None` **不是错误**，而是「当前不可见」：行列下标越界，或分组态下该行属于已折叠的组。
- 行下标是**数据行号**。分组态下数据行号 ≠ 视觉行序（组带行占独立槽位、组内按 key 重排），
  几何已按槽位换算，无需应用侧感知分组。
:::

## 渲染日志与 view 归属

排查「画面与数据不符」时，日志必须能回答「这一笔是谁、画在哪」。Table 侧的 TEXT 级日志：

| 日志行 | 覆盖 |
|--------|------|
| `Table::render_cell_text called` | 默认列渲染的文本格（含截断后**实际绘制**的字符串与矩形） |
| `Table::render_cell_child called` | `Column` 内自定义单元格子件（带 `child_id` 与模板原始文本） |
| `Table::render_row_template called` | `TableRowLayout` 整行模板 |
| `Table[<id>] 列宽自适应` | 拉伸后的实际列宽 / `scale` / 行高 / 行步进 / 表头高 |

所有 `::render called` 系列日志（含 [Label](label.md)、[Button](button.md)）行首都带 `view=<id> window=<id>` 前缀，
由渲染入口（整树重绘、增量脏件重绘、常驻层重绘）统一注入——多窗 / 多 view 同时存在时靠它分辨这一笔出自哪个视图，
未接入渲染入口的独立绘制显示为 `view=- window=-`。日志级别为 `debug`，把 log filter 调到 `info` 即整体关闭。

进程内 `@click` 注入与上述几何 / 渲染证据的组合用法，见
[界面自动化与进程内事件注入](ui_automation.md)。

## 命令式行集跨整树重建存活

经 `global_api::with_widget_by_id::<Table, _>(id, |t| t.set_data(rows))` 灌入的行**只活在组件实例里**：
DSL 没写 `data:`、模型里也没这份集合。而整树重建（resize / DPI 变化 / 热重载，以及**动态建窗与原地导航
在 `on_create` 之后的二次构建**）会 `clear()` 后按 DSL 重建 ⇒ 新实例 `data` 为空，**表体全白**。

 原本只搬「点一下就变」的交互态（排序 / 分组 / 折叠组 / 树展开 / 勾选 / 选中），
恰恰漏了这份最显眼的数据。现在 `TableRuntimeState` 多一项 `rows`：

| 项 | 口径 |
|----|------|
| 认领判据 | `data` **无 `{{}}` 绑定**且当前非空。绑定表的数据归模型所有，重建路径的 RE-SYNC 会从 `view_ref` 重读推下来 |
| 搬什么 | 普通表搬可见行 `data`；**树形表搬顶层节点 `source_data`**（展开态由 `tree_expanded` 另行搬运、回注后重新扁平化；搬扁平可见行会把子行重复计入顶层） |
| 回注时机 | 在数据 RE-SYNC 与 `{{}}` 绑定重放**之后**，且**仅当新实例仍无行**时才回灌（第二道守卫：模型刚推下的新行优先） |
| 回注顺序 | 行集先落地（⓪），再施加排序（①）/ 树展开（②）/ 分组（③），最后按 key 找回勾选与选中下标（④）——空表回注等于全部落空 |

::: warning 集合绑定登记在另一张表里
`data:` / `options:` / `model:` 的 `{{}}` 绑定登记在 `options_bindings` 而**不是** `attr_bindings`，
而快照的 `bound_attrs` 判据表原本只从后者构建 ⇒ 绑定表会被误判为「无绑定」而认领旧行，
回注时盖掉 RE-SYNC 刚重读的新数据。重建入口已把这三个属性名补进对应 widget 的清单（各组件只认自己关心的名字）。
:::

空表不搬（`rows: None`）：既省一次回注与标脏，也让「业务把行删空」与「从未灌过」同归 DSL 初值。

门禁测试（`table::tests`）：`imperative_rows_survive_rebuild`、
`rows_and_sort_restore_together_into_empty_instance`、`bound_rows_are_left_to_the_model`、
`tree_rows_carry_top_level_nodes_not_flattened`；既有 `sort_checked_and_selected_survive_roundtrip`
的「无交互态不交载荷」断言已按新契约改为「有行即交载荷、空表才不交」。

分页条的同类补齐见 [Pagination 命令式分页态](pagination.md#命令式分页态跨整树重建存活m69h29)，
列表见 [List 命令式行集](list.md#命令式行集跨整树重建存活m69h29)。

## 文本划选与复制

> **触发来源**：用户诉求（2026-11-17「table 里面的文本数据要能鼠标涂上并复制内容」）。
> **拍板口径**：选区范围 =**单格内划选**（不做跨格矩形选区、不做双击选整格）；复制触发 =**仅 `Ctrl+C`**
> （不做「选中即自动复制」、不做右键菜单）。

在单元格文本上按住左键横向拖动即出高亮选区，`Ctrl+C` 写入系统剪贴板。**无需 DSL 开关、无需先获得焦点**
（`Ctrl+c` 走按键分发遍历全部表格，只在编辑态让路）；悬在可划选的文本格上是 I-beam 光标。

| 项 | 口径 |
|----|------|
| 起锚 | `handle_mouse_pressed` 开头统一调 `begin_text_press(mx, my)`：命中文本格则起锚，落在别处**顺带清掉旧选区**（点别的表 / 别的控件同义于「取消选区」） |
| 选区 | 只记 `(行, 列, 起边界, 止边界, 文本)`；行列恒取锚点 ⇒ 跨行 / 跨格拖动**钳制在起始格内** |
| 高亮 | 底色 `theme.input_selection_color`（与 [Input](input.md) 选区同色），画在文字**之前**，纵向取文本行高上下各扩 2 / 3 px |
| 复制 | `Ctrl+c → copy_selected_text() → platform::clipboard_put`，与 Input / TextArea / Code 同范式；**无选区时不消费本次按键**（表格不拦别的组件的复制） |
| 抬起 | 锚点即清、**选区保留**（松手后仍可 `Ctrl+C`）；再按别处才作废 |
| 作废 | 数据重绑 / 排序 / 分组 / 折叠 / 换序 / 树展开（统一挂在 `rebuild_row_slots` 与换绑复位）——行号语义已变，残留高亮会指错行 |
| 光标 | `CursorShape::Text`（I-beam），判定与起锚同一门控 |

**不起锚的区域**（各有自己的拖拽语义，划选不得抢走）：表头带（排序、列宽拖拽热区）、选择列 gutter（复选框 / 组折叠）、
横竖滚动条命中带、分组带行（折叠）、带 `cell-template` 的模板格（子件 `@click`）、表格界外。
**合并格（`span-method`）激活时整表不参与划选**——文本归锚点格绘制，按本列几何划选必然错位。

::: tip 截断格：拖过省略号能拿到被盖住的尾串
选区边界按**绘制串**（实际画出来的那串，含 `…`）计数，高亮才能与画面逐像素对齐；取出时映射回全文：
默认与 `elide: end` 的绘制串是「全文前缀 + `…`」，故末边界越过省略号即视为吃到全文末尾，
复制回来的是**真实尾串**而不是 `ABCD…`。声明 `elide: start | middle` 时绘制串并非全文前缀（中间也插了省略号），
只能如实取可见片段。字符边界表由逐字实测后按整串实测宽等比校正，**命中与高亮共用同一张表**，
左右拖拽顺序不同不会抖动。
:::

**几何单一真源**：单元格文本的字号 / 内边距 / 省略号截断 / 对齐落位 / 垂直居中原本散在渲染分支里，
现收敛为 `cell_text_geometry_of` 一处，渲染与划选同时调用它（旧实现对齐用 `len()×字号×0.6` 估算，CJK 必错位）。
划选侧的落位 x 走锁定带 + 横向滚动、y 走槽位 + 纵向滚动，与 [`cell_rect`](#单元格几何查询外部定位--调试取证)
同一批出口 ⇒ **滚动后、分组后、折叠后划选依旧贴字**，不需要任何位置缓存。

**宿主接线**（三条路径，行为一致）：顶层 registry 的按下 / 拖拽快路径 / 拖拽慢路径 / 抬起 / 按键五臂，
以及外层 [ScrollView](scrollview.md) 的内层表格转发（`is_inner_scrollbar_dragging` / `handle_content_drag` /
`handle_mouse_release` / `handle_key_event`，拖拽取**内容空间** x）；**A 通道 DSL 自定义组件模板**
（`Component { name: "X"; Table { ... } }`）也落在这两条上——展开发生在 `locate()` **之前**，
展开产物就是普通内置子树，故宿主拿到的 tag 仍是 `Table`、命中仍走既有 Table 臂，
模板内的表格天然可划选（常驻门禁 `template_nested_table_is_selectable_through_the_host` 钉住）。
表格不公开内部字段，宿主靠只读的 `is_text_pressing()` 保持拖拽目标——与滚动条拖拽同一惯例。

::: warning 两类宿主目前不支持，且原因各不相同
- **Dropdown**：一期只有「触发器 + `ContextMenuItem` 列表」，**没有内容插槽**（工厂只收菜单项子标签）
  ⇒ 「Dropdown 内嵌表格」在本框架不成立；需要弹层里的表格请用 `Dialog` / `Popup` + ScrollView 承载。
- **B 通道源码自定义组件**（`impl CustomWidget`）内嵌表格：框架只有 `on_mouse_press` / `on_mouse_release` /
  `on_mouse_hover` 三个通用钩子，**拖拽链全是按内置具体类型 downcast**、也没有通用拖拽臂，按下兜底臂
  更不登记 `dragging_widget_id` ⇒ 实现者能在按下时自转 `handle_mouse_pressed` 起锚，但选区无法跟手扩展。
  补齐要动 `Widget` trait 面（新增通用拖拽钩子），超出划选本轮拍板范围。
:::

::: warning Tab 页内的表格暂不支持
`TabControl` 的内容点击只转发了 List / Tree，**没有 Table 的按下臂** ⇒ 直接挂在 Tab 页里的 Table 起不了锚
（放进 Tab 页内 ScrollView 里的则可以）。补齐要动 Tab 的嵌套派发面，本轮按拍板范围不扩。
:::

只读 API：`get_selected_text()`、`has_text_selection()`、`clear_text_selection()`、`copy_selected_text()`。

门禁测试（`table::text_select_tests`，11 颗）：`drag_across_the_whole_cell_selects_full_text`、
`partial_drag_selects_a_prefix_growing_with_x`、`truncated_cell_still_copies_the_hidden_tail`、
`drag_out_of_the_row_stays_clamped_in_the_anchor_cell`、`header_gutter_template_and_group_band_never_anchor`、
`rebind_and_sort_and_regroup_invalidate_the_selection`、`release_keeps_selection_but_drops_the_press_anchor`、
`copy_consumes_the_key_only_when_a_selection_exists`（**不劫持用户剪贴板**，只断言反面）、
`selection_highlight_is_painted_inside_the_text_band`（像素 diff：高亮落在文本行带内、带外零变化）、
`selection_stays_on_the_glyphs_at_200_percent_scale`（**高 DPI 替身**：同一把对账在 `set_scale_factor(2.0)`
下重跑——物理行带 [72,108) 与本列 x<600 外零变化，且 200% 下整格划选仍取到全文）、
`template_nested_table_is_selectable_through_the_host`（A 通道模板内的表经 ScrollView 宿主代转可划选）。
回归 core **940 passed / 0 failed / 3 ignored**（2026-11-17 本机无头读数）。
真机仍未验：拖过列右缘与横向滚动条带的**观感**、触屏长按拖动能否起锚（本机无触屏）。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [List 列表](list.md)
- [Tree 树形控件](tree.md)

## 排序代理与源行号（2026-12-09）

排序只重排 RowProxy/显示槽位，不改源数据顺序。选中、勾选、编辑提交和回调使用源行下标，模板 index 使用显示槽位；cell_rect 接受源下标并映射到显示位置。合并单元格的布局与 value_of 按显示序列计算，编辑归并到锚点对应源行；SpanArgs.rows 仍是源数据，排序后查相邻显示行请用 value_of。
