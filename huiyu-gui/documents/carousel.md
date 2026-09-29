# Carousel 轮播图

## 概述

轮播图（Carousel）以走马灯形式在多个内容项之间切换，支持左右箭头手动切换、底部指示点跳转、页码显示与自动播放。它实现了 `Widget` trait，可在 `.ui` 文件中通过 `Carousel` 标签声明，子项使用 `CarouselItem` 描述每一页的内容文本。

## 代码演示

### 基础轮播

```qml
Carousel {
    width: 400px
    height: 240px
    CarouselItem { content: "第一张幻灯片" }
    CarouselItem { content: "第二张幻灯片" }
    CarouselItem { content: "第三张幻灯片" }
}
```

### 自动播放

`autoplay: true` 开启自动轮播，`interval` 设置每页停留毫秒数（默认 3000）。

```qml
Carousel {
    width: 400px
    height: 240px
    autoplay: true
    interval: 2000
    CarouselItem { text: "Banner A" }
    CarouselItem { text: "Banner B" }
}
```

## Carousel Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| autoplay | 是否自动轮播 | boolean | true / false | false |
| interval | 自动轮播间隔（毫秒） | number | — | 3000 |

### CarouselItem Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| content | 该页显示的内容文本（`text` 的别名） | string | — | `""` |
| text | 同 `content` | string | — | `""` |

## Carousel API

| 方法 | 说明 |
|------|------|
| `add_item(content)` | 追加一个轮播项 |
| `set_autoplay(enabled)` | 开关自动播放 |
| `set_autoplay_interval(ms)` | 设置轮播间隔 |
| `next()` / `prev()` | 切换到下一页 / 上一页（循环） |
| `go_to(index)` | 跳转到指定页 |
| `update()` | 依据间隔推进自动播放（每帧调用） |
| `handle_click(mx, my)` | 处理箭头/指示点点击，返回是否切换 |
| `get_current_item()` / `get_item_count()` | 获取当前项 / 总项数 |

## Carousel Events

Carousel 不派发 DSL 事件；切换通过点击箭头/指示点或自动播放内部处理。

::: warning 注意
- 当前实现每页内容为**纯文本**（居中显示），并叠加页码 `n/总数`；如需图片轮播请结合 `Image`/`Canvas` 自行扩展。
- 指示点仅在项数大于 1 时显示；箭头始终显示，点击循环切换。
- 自动播放依赖 `update()` 被周期性调用（渲染循环内驱动）。
:::

## 相关组件

- [Image 图片](image.md)
- [ScrollView 滚动容器](scrollview.md)
