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

```qml
Divider {
    width: match_parent
    text: "Section Title"
    style: dotted
    color: #666670
    thickness: 1
}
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
| color | 线条颜色 | string | 颜色值 | 主题色 |
| thickness | 线宽 | number (px) | — | — |
| margin | 线外边距 | number (px) | — | — |

## 相关组件

- [Container 布局容器](container.md)
- [Label 文本标签](label.md)
