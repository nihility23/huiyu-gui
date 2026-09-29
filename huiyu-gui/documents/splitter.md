# Splitter 分隔器

## 概述

分隔器（Splitter）提供一个**可拖拽的分隔条**，把区域一分为二，用户拖动分隔条调整两侧面板的占比。支持水平（左右分栏，分隔条垂直）与垂直（上下分栏，分隔条水平）两种方向，并可限制拖拽比例范围。拖拽时采用增量渲染，只重绘分隔条新旧位置之间的区域，性能友好。可在 `.ui` 文件中通过 `Splitter` 标签声明。

## 代码演示

### 左右分栏

```qml
Splitter {
    width: 600px
    height: 400px
    direction: horizontal
    ratio: 0.3
    bar-thickness: 4
    min-ratio: 0.1
    max-ratio: 0.9
}
```

### 上下分栏

```qml
Splitter {
    width: 600px
    height: 400px
    direction: vertical
    ratio: 0.5
}
```

## Splitter Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| direction | 分隔方向 | string | horizontal（左右）/ vertical（上下） | horizontal |
| ratio | 分隔条位置比例（0~1） | number | — | 0.5 |
| bar-thickness | 分隔条厚度（px） | number | — | 4 |
| min-ratio | 左/上侧最小比例 | number | — | 0.1 |
| max-ratio | 右/下侧最大比例（左/上侧上限） | number | — | 0.9 |

## Splitter API

| 方法 | 说明 | 返回 |
|------|------|------|
| `set_direction(dir)` | 设置方向（`SplitDirection`） | — |
| `set_split_ratio(ratio)` | 设置分隔比例（自动 clamp 到 `[min_ratio, max_ratio]`） | — |
| `first_panel_rect()` | 左/上面板矩形 `(x, y, w, h)` | `(f32, f32, f32, f32)` |
| `second_panel_rect()` | 右/下面板矩形 `(x, y, w, h)` | `(f32, f32, f32, f32)` |

## Splitter Events

Splitter 不派发 DSL 事件；拖拽由内部 `Clickable` / `Hoverable` 处理。

::: warning 注意
- 分隔方向语义：`horizontal` = 左右布局（分隔条为竖线，可左右拖）；`vertical` = 上下布局（分隔条为横线，可上下拖）。
- Splitter 绘制两个面板的**背景矩形**并给出 `first/second_panel_rect` 供布局参考，但不自动把子控件放入面板；需自行按面板矩形定位子内容。
- 悬停时分隔条变亮、拖拽时呈主题色，分隔条中部有三个指示点。
- 有效比例始终被夹在 `[min_ratio, max_ratio]` 区间内。
:::

## 相关组件

- [Container 容器](container.md)
- [ScrollView 滚动容器](scrollview.md)
