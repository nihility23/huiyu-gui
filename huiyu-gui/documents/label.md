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

::: warning 增量渲染与背景色（重要）
框架对单组件重绘走**增量路径**（不清屏，直接把脏组件叠画到上一帧像素上）。若 Label **无背景**（背景透明），在高频增量帧（如相邻 Canvas 拖拽）里重复叠画会因抗锯齿边缘逐帧累积而产⽣**文字残影/叠印**。因此位于动态区域附近的 Label 应显式设 `background-color`（与父容器同色即可，如 `#ffffff`），使其每帧用整块背景自擦除。文本真正变化时框架会自动走全量渲染，无需担⼼。
:::

## 运行时方法（命令式）

| 方法 / 属性 | 说明 |
|------|------|
| `set_widget_attr(id, "text", ..)` | 动态改文本（文本变化会触发全量重绘避免叠印） |
| `set_widget_attr(id, "color"/"background-color", ..)` | 动态改前景 / 背景色 |
| `set_font_size` / `set_color` / `set_background` | 直接持有 `Label` 时的命令式设值 |
| `set_h_align` / `set_v_align` | 运行期改对齐（`HAlign`/`VAlign`） |

## 相关组件

- [Textarea 文本域](textarea.md)
- [Image 图片](image.md)
- [Tooltip 文字提示](popover.md)
