# Breadcrumb 面包屑

## 概述

面包屑（Breadcrumb）用于展示当前页面在层级结构中的位置，并提供快速返回上层的路径导航。它由一系列**导航项**（`BreadcrumbItem`）和项之间的**分隔符**组成，最后一项以普通文本色显示（当前位置），其余项以链接色（蓝色）显示。

::: tip 用法
Breadcrumb 同时支持 **DSL 声明**（`.ui` 中以 `Breadcrumb` 标签 + `BreadcrumbItem` 子节点）与 **Rust API** 手动创建两种方式。
:::

### DSL 声明（.ui）

```qml
Breadcrumb {
    width: 400px
    separator: "/"
    BreadcrumbItem { label: "首页" href: "/" }
    BreadcrumbItem { label: "用户管理" href: "/user" }
    BreadcrumbItem { label: "详情" }    # 最后一项无 href（当前位置）
}
```

## 代码演示

### 构造并添加导航项

```rust
let mut bc = Breadcrumb::new(20.0, 40.0);
bc.add_item("首页", Some("/"));
bc.add_item("用户管理", Some("/user"));
bc.add_item("详情", None);          // 最后一项通常无链接
```

### 批量添加（无链接）

```rust
let mut bc = Breadcrumb::new(20.0, 40.0);
bc.add_items(vec!["首页", "订单", "订单详情"]);
```

### 自定义分隔符

```rust
bc.set_separator("/");
```

### 处理点击

`handle_click` 命中某个导航项时返回其索引，据此做路由跳转。

```rust
if let Some(index) = bc.handle_click(mx, my) {
    let items = bc.get_items();
    if let Some(Some(href)) = items.get(index).map(|it| it.href.as_ref()) {
        // 跳转到 href
    }
}
```

### 绘制

```rust
bc.render(&mut *render);
```

## Breadcrumb Attributes（DSL）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| separator | 项之间分隔符 | string | `"›"` |
| width / height | 尺寸 | — | 宽至少 200 / 高 30 |

### BreadcrumbItem（子节点）

| 参数 | 说明 | 类型 |
|------|------|------|
| label | 导航项文本 | string |
| href | 关联链接（可省，最后一项常省） | string |

## Breadcrumb API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y)` | 在坐标 `(x, y)` 创建面包屑，分隔符默认 `"›"` | `Breadcrumb` |
| `add_item(label, href)` | 追加一个导航项，`href` 为 `Option<&str>` 链接 | — |
| `add_items(items)` | 批量追加多个纯文本项（均无链接） | — |
| `set_separator(separator)` | 设置项之间的分隔符文本 | — |
| `handle_click(mx, my)` | 命中导航项返回其索引，否则 `None` | `Option<usize>` |
| `get_items()` | 获取全部导航项引用 | `&[BreadcrumbItem]` |
| `get_item_count()` | 获取导航项数量 | `usize` |
| `clear()` | 清空所有导航项 | — |
| `render(render)` | 绘制面包屑 | — |

## BreadcrumbItem

| 字段 | 说明 | 类型 |
|------|------|------|
| label | 导航项显示文本 | `String` |
| href | 关联链接地址（可选） | `Option<String>` |

::: warning 注意
- 绘制时最后一项使用浅灰文字（当前位置），其余项使用蓝色链接文字，分隔符为灰色。
- 命中测试基于文本宽度估算，项高度固定为约 20px；如需精确布局请在容器内配合定位使用。
:::

## 相关组件

- [Tab 标签页](tab.md)
- [Menu 说明](menu_bar.md)
