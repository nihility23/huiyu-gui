# Border 边框

## 概述

边框（Border）用于在组件外围绘制线条，配合圆角可构建卡片、输入框等常见视觉样式。绝大多数组件通过统一的通用属性支持边框设置。

## 代码演示

### border 简写

`border` 属性接受三个值：`宽度 线型 颜色`（与 CSS 简写一致，无需引号）。

```qml
Label {
    text: "Card"
    width: 200px
    height: 80px
    border: 1px solid #50505a
    border-radius: 8px
    background-color: #323237
}
```

### 分项设置

也可以分别用 `border-width`、`border-color` 控制边框，`border-radius` 控制圆角。

```qml
Button {
    text: "Rounded"
    border-width: 2px
    border-color: #4c8bf5
    border-radius: 6px
}
```

## 通用边框属性

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| border | 边框简写 | — | `宽度 线型 颜色`（如 `1px solid #888888`） | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值（见 [Color 色彩](color.md)） | — |
| border-radius | 圆角半径 | number (px) | — | 0 |

::: tip 说明
- 线型当前支持 `solid`（实线）；分割线（Divider）另有 `dashed` / `dotted` 线型，见 [Divider 分割线](divider.md)。
- 颜色支持 `#rrggbb`、`#rrggbbaa` 与英文色名，详见 [Color 色彩](color.md)。
- `border-color` 亦支持 CSS 风格 **线性渐变** `linear-gradient(...)`；渐变值在 `.ui` 中**必须整体加双引号**（如 `border-color: "linear-gradient(to right, #30cfd0, #330867)"`），语法与方向/色标详见 [Color 色彩](color.md#渐变色linear-gradient)。
- `border-radius` 对 Button / Label / Input / Image / 布局容器等均生效。
:::

## 相关组件

- [Color 色彩](color.md)
- [Divider 分割线](divider.md)
- [Container 布局容器](container.md)
