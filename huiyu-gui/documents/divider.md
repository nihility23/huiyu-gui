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

## Divider Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| orientation | 方向 | string | horizontal / vertical | horizontal |
| style | 线型 | string | solid / dashed / dotted | solid |
| text | 分割线中间文字 | string | — | — |
| color | 线条颜色 | string | 颜色值 | 主题色 |
| thickness | 线宽 | number (px) | — | — |
| margin | 线外边距 | number (px) | — | — |

## 相关组件

- [Container 布局容器](container.md)
- [Label 文本标签](label.md)
