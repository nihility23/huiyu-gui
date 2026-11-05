# Divider 分割线

## 概述

分割线（Divider）用于区隔内容的线条，可水平或垂直放置，支持实线、虚线、点线三种线型。

## 代码演示

### 水平分割线

```qml
Divider {
    width: match_parent
    height: 20px
    orientation: horizontal
    style: solid
}
```

### 垂直分割线

```qml
HLayout {
    height: 40px
    Label { text: "Left" }
    Divider { width: 20px height: 20px orientation: vertical style: dashed }
    Label { text: "Right" }
}
```

### 带文字的分割线

文字的水平中线压在分割线上（字形上下各半压在线的两侧），文字两侧自动留 8px 间隔。文字字号用 `font-size`，文字颜色用 `text-color`（与线条 `color` 独立）。

```qml
Divider {
    width: match_parent
    height: 32px
    text: "Section Title"
    style: dotted
    color: #666670
    thickness: 1
    font-size: 16px
    text-color: #409eff
}
```

### 线型、粗细与颜色

`style` 取 `solid`（实线）/ `dashed`（虚线）/ `dotted`（点线），三者都受 `thickness` 与 `color` 控制。`thickness` 按整数像素绘制，不足 1px 时按 1px 画（否则取整为 0 会让整条线消失）。

```qml
Divider { width: match_parent height: 12px style: solid  thickness: 1px color: #c0c4cc }
Divider { width: match_parent height: 12px style: solid  thickness: 2px color: #909399 }
Divider { width: match_parent height: 16px style: solid  thickness: 4px color: #409eff }
Divider { width: match_parent height: 12px style: dashed thickness: 2px color: #e6a23c }
Divider { width: match_parent height: 16px style: dotted thickness: 3px color: #67c23a }
```

### 文字左 / 中 / 右定位

文字默认居中（`text-align: center`）。设为 `left` / `right` 时，`text-offset` 表示文字距分割线近端（左对齐距开头、右对齐距结尾）的距离；居中时 `text-offset` 无意义。

```qml
Divider { width: match_parent text: "左对齐" text-align: left  text-offset: 24px }
Divider { width: match_parent text: "居中"   text-align: center }
Divider { width: match_parent text: "右对齐" text-align: right text-offset: 24px }
```

## Divider Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| orientation | 方向 | string | horizontal / vertical | horizontal |
| style | 线型 | string | solid / dashed / dotted | solid |
| text | 分割线文字 | string | — | — |
| text-align | 文字水平位置 | string | left / center / right | center |
| text-offset | 文字距近端距离（左=距开头 / 右=距结尾，center 无效） | number (px) | — | 0 |
| font-size | 文字字号 | number (px) | — | 12 |
| text-color | 文字颜色（与线条 color 独立） | string | 颜色值 | #a0a0aa |
| color | 线条颜色 | string | 颜色值 | #50505a |
| thickness | 线宽（整数像素，不足 1px 按 1px 绘制） | number (px) | — | 1 |
| margin | 线外边距 | number (px) | — | 0 |

## 相关组件

- [Container 布局容器](container.md)
- [Label 文本标签](label.md)
