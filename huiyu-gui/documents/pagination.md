# Pagination 分页

## 概述

分页（Pagination）用于将大量数据按页展示并提供翻页操作。组件由若干功能块横向排布组成：

- **总条数**：`共 N 条` 文本
- **首页 / 尾页**按钮
- **上一页 / 下一页**按钮（`<` / `>`）
- **页数卡片**：`1, 2, …, N` 省略号样式的页码卡片（**始终显示，不可关闭**）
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

总页数超过 7 时，自动折叠为「首页 + 省略号 + 当前页邻域 + 省略号 + 尾页」：

```qml
Pagination {
    total: 500
    page-size: 10
    current: 5
    width: match_parent
    height: 40px
}
```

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
- 总页数 ≤ 7 时页数卡片全部显示；否则恒显首页/尾页，仅展示当前页 ±1 的邻域窗口，间隙以 `…` 省略号占位。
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
| `"page-size-options"` | 逗号分隔的每页条数选项 |
| `"show-total"` / `"show-first"` / `"show-last"` / `"show-prev"` / `"show-next"` / `"show-jumper"` / `"show-size-changer"` | 各功能块显隐（`true`/`false`/`1`/`0`） |

## 相关组件

- [Table 表格](table.md)
- [Select 下拉选择](select.md)
