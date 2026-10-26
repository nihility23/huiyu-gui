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
| background-color | 背景色 | string | 颜色值 | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| scroll-easing | 滚动渐进（缓动）曲线开关：滚轮/触屏逐格输入补间追及到位 | string | `on` / `off` | `on` |
| scroll-inertia | 惯性（fling）开关：连续滚动松手后按末速度指数衰减滑行 | string | `on` / `off` | `on` |
| :hover 块 | 条目悬停背景（background-color） | — | 颜色值 | 主题色 |
| :clicked 块 | 条目选中（锁定）背景（background-color） | — | 颜色值 | — |

## ListItemLayout（子节点）

| 说明 |
|------|
| 列表条目模板容器。其第一个子节点作为条目布局模板，按 `data` 逐条实例化；模板内用 `$字段名` 取当前项字段、`$index` 取序号。 |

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

## 相关组件

- [Table 表格](table.md)
- [Tree 树形控件](tree.md)
- [ScrollView 滚动容器](scrollview.md)
