# Label 文本标签

## 概述

文本标签（Label）用于显示一段静态或绑定的文本，是最基础的展示组件。别名 `Text` 与 `Label` 等价。

## 代码演示

### 基础用法

```qml
Label {
    text: "Label Label"
    font-size: 14px
    color: #e0e0e0
    width: 120px
    height: 36px
    h-align: center
    v-align: center
}
```

### 对齐方式

`h-align` 支持 `left` / `center` / `right`，`v-align` 支持 `top` / `center` / `bottom`。

```qml
Label { text: "左对齐" h-align: left }
Label { text: "居中"   h-align: center v-align: center }
Label { text: "右对齐" h-align: right }
```

### 带边框与背景的标签

```qml
Label {
    text: "Badge"
    color: #ffffff
    background-color: #4c8bf5
    border-radius: 4px
    border-width: 1px
    border-color: #6ba1ff
    font-size: 12px
}
```

### 文本内容绑定

`text` 可直接绑定模型字段（`String` 类型），字段更新时自动刷新。

```qml
Label { text: {{title}} }
```

列表 / 表格 / 树的模板内则使用 `$字段` 语法引用当前项，见 [List 列表](list.md)。

## Label Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| text | 文本内容 | string / 绑定 | — | — |
| font-size | 文字字号 | number (px) | — | 14 |
| color | 文字颜色 | string | 颜色值 | 主题色 |
| background-color | 背景色 | string | 颜色值 | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | 0 |
| h-align | 水平对齐 | string | left / center / right | left |
| v-align | 垂直对齐 | string | top / center / bottom | top |
| :hover 块 | 悬停态样式（background-color / color） | — | 颜色值 | — |

## 相关组件

- [Textarea 文本域](textarea.md)
- [Image 图片](image.md)
- [Tooltip 文字提示](popover.md)
