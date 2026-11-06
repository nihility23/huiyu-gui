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

::: tip 布局与省略号
- 各功能块按「总条数 → 首页 → 上一页 → **页数卡片** → 下一页 → 尾页 → 每页条数 → 跳转」顺序从左到右排布，垂直居中。
- 页码区共占 `pager-count` 个槽位（默认 7）：总页数 ≤ 槽位数时全部显示，否则恒显首尾页并用省略号补位，卡片总数不随当前页漂移。
- 当前页靠左只出现尾部省略号，靠右只出现前置省略号，居中时两侧都有，中间段为「槽位数 − 4」个连续页并以当前页居中。
- 点击省略号向前 / 向后跳转 5 页。
- 页数为 `ceil(total / page-size)`，至少 1 页；切换每页条数会自动将当前页夹取到合法区间。
:::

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

## 相关组件

- [Table 表格](table.md)
- [Select 下拉选择](select.md)
