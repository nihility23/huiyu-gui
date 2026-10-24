# ScrollView 滚动容器

## 概述

滚动容器（ScrollView）用于承载超出可视区域的内容。内容高度超过视口时，自动在窗口最右边缘显示 **外挂滚动条**；内部组件随 `scroll_offset` 一起滚动，支持嵌套 ScrollView。

## 代码演示

### 基础用法

将 ScrollView 直接置于 `Window` 下并 `match_parent`，把所有需要滚动的内容放入其中。

```qml
Window {
    title: "Huiyu GUI Demo"
    width: 1000px
    height: 800px

    ScrollView {
        width: match_parent
        height: match_parent
        space: 8px                       # 内部子组件垂直间距
        background-color: #1e1e23

        Label { text: "Section 1" }
        # ... 大量内容
        Button { text: "Load More" @click: "on_load_more" }
    }
}
```

### 内容组织

- ScrollView 的子组件会被包装为一个内部 `VLayout` 垂直堆叠，`space` 作为它们的垂直间距。
- 浮层类组件（[Dialog](dialog.md) / [Popup](popup.md)）应放在 `Window` 下而非 ScrollView 内，以免随滚动偏移。

```qml
ScrollView {
    width: match_parent
    height: match_parent
    space: 12px
    HLayout { /* 一行组件 */ }
    Table { /* ... */ }
    List  { /* ... */ }
}
```

## ScrollView Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| width / height | 视口尺寸 | — | px / match_parent | — |
| space | 内部子组件的垂直间距 | number (px) | — | 0 |
| background-color | 内容区背景色 | string | 颜色值 | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |

## 交互说明

| 操作 | 行为 |
|------|------|
| 滚轮 / 拖动滚动条 | 上下滚动内容，偏移变化时派发 `@scroll` |
| 内容超出视口 | 自动显示右侧外挂滚动条 |
| 内部交互组件（Button/Select 等） | 命中检测会扣除滚动偏移，坐标自动换算 |

## ScrollView Events

ScrollView 自身产生 `@scroll` 事件，并把**内部内容组件**的事件转发出来（对照源码 `WidgetRegistry` / `ScrollView::set_scroll_offset`）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @scroll | 滚动偏移**实际变化**时（滚轮、拖滑块、点击轨道、程序滚动均经 `set_scroll_offset(_x)` 发出；内层嵌套 ScrollView 的滚动也会继续上冒） | `event.value` = 新滚动偏移（纵向为 scroll_offset，横向为 scroll_offset_x，同一事件类型不区分轴向） |
| @click | 点击到内容里带 handler 的组件时 | `event.value` = 被点击子组件的 handler 名 |
| @input | 键盘输入转发给内容中的输入组件、且内容发生变化时 | 无 value（内部输入组件自身的 `@input` 则携带其实时文本，以内部组件 id 派发） |

```qml
ScrollView {
    id: "content_slot"
    width: match_parent
    height: match_parent
    @scroll: "on_content_scroll"   # 回调里 event.value 即最新滚动偏移
    # ... 内容
}
```

::: tip
内部组件（Button/Input/Select…）通常直接在自己的节点上写 `@click` / `@change` 即可，事件会正常派发；ScrollView 的这几个事件用于在容器层统一处理内容点击/滚动的少数场景（如滚动时隐藏悬浮元素、依据偏移做滚动阴影）。
:::

::: warning 注意
- 滚动默认走「清空内容区 + 视口裁剪内整页重绘」，不复用上一帧像素；早期为移动端性能启用的「条带 blit 复用」（只平移旧像素、仅补绘新露出窄条）会残留未被补绘条带覆盖的旧帧像素，叠加后形成竖直拖影（Android 触屏拖动最明显），已在所有平台默认关闭；仅保留 `HYGUI_SCROLL_BLIT=1` 环境变量供性能对比时临时开启。
- ScrollView 内部的 Select / RadioGroup 等组件的状态（选中项）在视图重建后会保留，其浮层（下拉面板）以 Overlay 渲染，不随内容滚动。
:::

## 相关组件

- [Container 布局容器](container.md)
- [List 列表](list.md)
- [Table 表格](table.md)
